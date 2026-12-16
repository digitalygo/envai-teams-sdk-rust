use crate::client_tools::{CallIdentity, CallState, CallStore, ToolError};
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection, Row};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::time::{Duration, Instant};

/// Explicit caller-owned migration. This Rust table records the optional task scope.
pub const POSTGRES_CALL_STORE_SCHEMA: &str = r#"
CREATE TABLE envai_rust_client_tool_calls (
    identity_key CHAR(64) PRIMARY KEY,
    namespace TEXT NOT NULL,
    chat_id TEXT NOT NULL,
    call_id TEXT NOT NULL,
    turn_id TEXT NOT NULL,
    task_id TEXT,
    state TEXT NOT NULL CHECK (state IN ('started', 'submitted', 'resolved', 'ambiguous')),
    version BIGINT NOT NULL DEFAULT 1 CHECK (version > 0)
)
"#;

const TIMEOUT: Duration = Duration::from_secs(10);
const READ: &str = "SELECT namespace,chat_id,call_id,turn_id,task_id,state,version FROM envai_rust_client_tool_calls WHERE identity_key=$1";
const READ_LOCKED: &str = "SELECT namespace,chat_id,call_id,turn_id,task_id,state,version FROM envai_rust_client_tool_calls WHERE identity_key=$1 FOR UPDATE";

type Result<T> = std::result::Result<T, ToolError>;

#[derive(Debug)]
enum Operation {
    Read,
    Claim,
    Record(CallState),
}

enum Reply {
    State(Option<CallState>),
    Claimed(bool),
    Recorded,
}

struct Request {
    op: Operation,
    id: CallIdentity,
    key: String,
    deadline: Instant,
    reply: SyncSender<Result<Reply>>,
}

/// Stores only call identity, state and version, never arguments or tool output.
/// Select one stable, non-secret namespace per Teams deployment and project.
/// Create the table explicitly before use. Existing claims are never reclaimed.
pub struct PostgresCallStore {
    namespace: String,
    commands: SyncSender<Request>,
}

impl PostgresCallStore {
    pub fn new(database_url: impl Into<String>, namespace: impl Into<String>) -> Result<Self> {
        let database_url = database_url.into();
        let namespace = namespace.into();
        if database_url.is_empty() || namespace.is_empty() || namespace.len() > 4096 {
            return Err(ToolError::Store);
        }
        let (commands, requests) = mpsc::sync_channel(32);
        let storage_namespace = namespace.clone();
        let (ready, check) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("envai-postgres-call-store".into())
            .spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build();
                match runtime {
                    Ok(runtime) => {
                        let _ = ready.send(Ok(()));
                        serve(runtime, &database_url, &storage_namespace, &requests);
                    }
                    Err(_) => {
                        let _ = ready.send(Err(ToolError::Store));
                    }
                }
            })
            .map_err(|_| ToolError::Store)?;
        check
            .recv_timeout(TIMEOUT)
            .map_err(|_| ToolError::Store)??;
        Ok(Self {
            namespace,
            commands,
        })
    }

    pub fn state(&self, id: &CallIdentity) -> Result<Option<CallState>> {
        match self.request(id, Operation::Read)? {
            Reply::State(state) => Ok(state),
            _ => Err(ToolError::Store),
        }
    }

    fn request(&self, id: &CallIdentity, op: Operation) -> Result<Reply> {
        let key = identity_key(&self.namespace, id)?;
        let (reply, result) = mpsc::sync_channel(1);
        self.commands
            .try_send(Request {
                op,
                id: id.clone(),
                key,
                deadline: Instant::now() + TIMEOUT,
                reply,
            })
            .map_err(|_| ToolError::Store)?;
        result.recv_timeout(TIMEOUT).map_err(|_| ToolError::Store)?
    }
}

impl CallStore for PostgresCallStore {
    fn claim(&self, id: &CallIdentity) -> Result<bool> {
        match self.request(id, Operation::Claim)? {
            Reply::Claimed(claimed) => Ok(claimed),
            _ => Err(ToolError::Store),
        }
    }

    fn record(&self, id: &CallIdentity, state: CallState) -> Result<()> {
        match self.request(id, Operation::Record(state))? {
            Reply::Recorded => Ok(()),
            _ => Err(ToolError::Store),
        }
    }
}

fn identity_key(namespace: &str, id: &CallIdentity) -> Result<String> {
    let invalid = |s: &str| s.is_empty() || s.len() > 4096 || s.contains('\0');
    if invalid(namespace)
        || invalid(&id.chat_id)
        || invalid(&id.call_id)
        || invalid(&id.turn_id)
        || id.task_id.as_deref().is_some_and(invalid)
    {
        return Err(ToolError::Store);
    }
    let bytes =
        serde_json::to_vec(&(namespace, &id.chat_id, &id.call_id)).map_err(|_| ToolError::Store)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

fn serve(
    runtime: tokio::runtime::Runtime,
    url: &str,
    namespace: &str,
    commands: &Receiver<Request>,
) {
    let mut conn = None;
    while let Ok(request) = commands.recv() {
        let remaining = request.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            let _ = request.reply.send(Err(ToolError::Store));
            continue;
        }
        let result = runtime.block_on(async {
            tokio::time::timeout(remaining, async {
                if conn.is_none() {
                    let mut new = PgConnection::connect(url).await.map_err(store_error)?;
                    sqlx::query("SET statement_timeout = '8000ms'")
                        .execute(&mut new)
                        .await
                        .map_err(store_error)?;
                    conn = Some(new);
                }
                apply(conn.as_mut().ok_or(ToolError::Store)?, namespace, &request).await
            })
            .await
            .map_err(|_| ToolError::Store)?
        });
        if result.is_err() {
            conn = None;
        }
        let _ = request.reply.send(result);
    }
}

fn store_error(_: sqlx::Error) -> ToolError {
    ToolError::Store
}

async fn apply(conn: &mut PgConnection, namespace: &str, request: &Request) -> Result<Reply> {
    let id = &request.id;
    let key = &request.key;
    if matches!(request.op, Operation::Read) {
        let row = sqlx::query(READ)
            .bind(key)
            .fetch_optional(conn)
            .await
            .map_err(store_error)?;
        let state = row
            .map(|row| check_row(&row, namespace, id).map(|(state, _)| state))
            .transpose()?;
        return Ok(Reply::State(state));
    }
    let mut tx = conn.begin().await.map_err(store_error)?;
    let claim_rows = if matches!(request.op, Operation::Claim) {
        sqlx::query("INSERT INTO envai_rust_client_tool_calls(identity_key,namespace,chat_id,call_id,turn_id,task_id,state) VALUES($1,$2,$3,$4,$5,$6,'started') ON CONFLICT(identity_key) DO NOTHING")
            .bind(key).bind(namespace).bind(&id.chat_id).bind(&id.call_id)
            .bind(&id.turn_id).bind(id.task_id.as_deref())
            .execute(&mut *tx).await.map_err(store_error)?.rows_affected()
    } else {
        0
    };
    let row = sqlx::query(READ_LOCKED)
        .bind(key)
        .fetch_one(&mut *tx)
        .await
        .map_err(store_error)?;
    let (old, version) = check_row(&row, namespace, id)?;
    let answer = match request.op {
        Operation::Claim => Reply::Claimed(claim_rows == 1),
        Operation::Record(state) => {
            if let Some(next) = transition(old, state)? {
                let updated = sqlx::query("UPDATE envai_rust_client_tool_calls SET state=$1,version=version+1 WHERE identity_key=$2 AND version=$3")
                    .bind(next).bind(key).bind(version).execute(&mut *tx).await.map_err(store_error)?;
                if updated.rows_affected() != 1 {
                    return Err(ToolError::Store);
                }
            }
            Reply::Recorded
        }
        Operation::Read => unreachable!(),
    };
    tx.commit().await.map_err(store_error)?;
    Ok(answer)
}

fn check_row(
    row: &sqlx::postgres::PgRow,
    namespace: &str,
    id: &CallIdentity,
) -> Result<(CallState, i64)> {
    let namespace_matches = row.try_get::<&str, _>("namespace").map_err(store_error)? == namespace;
    if !namespace_matches
        || row.try_get::<&str, _>("chat_id").map_err(store_error)? != id.chat_id
        || row.try_get::<&str, _>("call_id").map_err(store_error)? != id.call_id
        || row.try_get::<&str, _>("turn_id").map_err(store_error)? != id.turn_id
        || row
            .try_get::<Option<&str>, _>("task_id")
            .map_err(store_error)?
            != id.task_id.as_deref()
    {
        return Err(ToolError::Store);
    }
    let version = row.try_get::<i64, _>("version").map_err(store_error)?;
    if version < 1 {
        return Err(ToolError::Store);
    }
    let state = match row.try_get::<&str, _>("state").map_err(store_error)? {
        "started" => CallState::Claimed,
        "submitted" => CallState::Submitted,
        "resolved" => CallState::Resolved,
        "ambiguous" => CallState::Ambiguous,
        _ => return Err(ToolError::Store),
    };
    Ok((state, version))
}

fn transition(old: CallState, state: CallState) -> Result<Option<&'static str>> {
    if old == CallState::Resolved {
        return Ok(None);
    }
    if state == CallState::Claimed {
        return Err(ToolError::Store);
    }
    if old == CallState::Ambiguous && state != CallState::Resolved {
        return Ok(None);
    }
    Ok(Some(match state {
        CallState::Submitted => "submitted",
        CallState::Resolved => "resolved",
        CallState::Ambiguous => "ambiguous",
        CallState::Claimed => unreachable!(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_call_slot_and_safety_transitions() {
        let mut id = CallIdentity {
            chat_id: "chat".into(),
            call_id: "call".into(),
            turn_id: "turn".into(),
            task_id: None,
        };
        let key = identity_key("project", &id).unwrap();
        assert_ne!(key, identity_key("other", &id).unwrap());
        id.turn_id = "other".into();
        id.task_id = Some("task".into());
        assert_eq!(key, identity_key("project", &id).unwrap());
        assert!(transition(CallState::Submitted, CallState::Claimed).is_err());
        assert_eq!(
            transition(CallState::Ambiguous, CallState::Submitted).unwrap(),
            None
        );
        assert_eq!(
            transition(CallState::Ambiguous, CallState::Resolved).unwrap(),
            Some("resolved")
        );
        assert_eq!(
            transition(CallState::Resolved, CallState::Ambiguous).unwrap(),
            None
        );
    }
}
