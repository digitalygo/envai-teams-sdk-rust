use super::manifest::unique_json;
use super::{failure, DefinitionSession, DefinitionSnapshot, DefinitionStore, Result};
use sha2::{Digest, Sha256};
use sqlx::{Connection, MySqlConnection, PgConnection, Row, SqliteConnection};
use std::str::FromStr;
use std::sync::mpsc::{self, Receiver, Sender, SyncSender};
use std::time::Duration;

pub const POSTGRES_DEFINITION_SCHEMA: &str =
    "CREATE TABLE envai_definition_state (scope TEXT PRIMARY KEY, snapshot JSONB NOT NULL)";
pub const MYSQL_DEFINITION_SCHEMA: [&str; 2] = [
    "CREATE TABLE envai_definition_state (scope VARBINARY(191) PRIMARY KEY, snapshot LONGTEXT NOT NULL) ENGINE=InnoDB",
    "CREATE TABLE envai_definition_locks (scope VARBINARY(191) PRIMARY KEY, owner VARCHAR(64) NOT NULL) ENGINE=InnoDB",
];
pub const SQLITE_DEFINITION_SCHEMA: [&str; 2] = [
    "CREATE TABLE envai_definition_state (scope TEXT PRIMARY KEY, snapshot TEXT NOT NULL)",
    "CREATE TABLE envai_definition_locks (scope TEXT PRIMARY KEY, owner TEXT NOT NULL)",
];

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_SNAPSHOT: usize = 32 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefinitionDialect {
    Postgres,
    MySql,
    Sqlite,
}

impl FromStr for DefinitionDialect {
    type Err = Box<dyn std::error::Error + Send + Sync>;

    fn from_str(name: &str) -> Result<Self> {
        match name {
            "postgres" => Ok(Self::Postgres),
            "mysql" => Ok(Self::MySql),
            "sqlite" => Ok(Self::Sqlite),
            _ => Err(failure("unsupported definitions SQL dialect")),
        }
    }
}

impl DefinitionDialect {
    pub fn schema(self) -> &'static [&'static str] {
        match self {
            Self::Postgres => &[POSTGRES_DEFINITION_SCHEMA],
            Self::MySql => &MYSQL_DEFINITION_SCHEMA,
            Self::Sqlite => &SQLITE_DEFINITION_SCHEMA,
        }
    }
}

pub struct SqlDefinitionStore {
    dialect: DefinitionDialect,
    database_url: String,
}

impl SqlDefinitionStore {
    pub fn new(dialect: DefinitionDialect, database_url: impl Into<String>) -> Self {
        Self {
            dialect,
            database_url: database_url.into(),
        }
    }
}

enum Work {
    Load(SyncSender<Result<DefinitionSnapshot>>),
    Save(String, SyncSender<Result<()>>),
    Close(SyncSender<Result<()>>),
}

struct SqlLease {
    commands: Sender<Work>,
}

impl DefinitionStore for SqlDefinitionStore {
    fn acquire(&self, scope: &str) -> Result<Box<dyn DefinitionSession + '_>> {
        if scope.is_empty()
            || (self.dialect != DefinitionDialect::Postgres && scope.len() > 191)
            || self.database_url.is_empty()
        {
            return Err(failure("invalid database or definition connection scope"));
        }
        let (commands, work) = mpsc::channel();
        let (ready, complete) = mpsc::sync_channel(0);
        let scope = scope.to_owned();
        let url = self.database_url.clone();
        let dialect = self.dialect;
        std::thread::Builder::new()
            .name("envai-definition-sql".into())
            .spawn(move || {
                sql_worker(dialect, &url, &scope, &work, &ready);
            })?;
        complete.recv_timeout(TIMEOUT + Duration::from_secs(1))??;
        Ok(Box::new(SqlLease { commands }))
    }
}

impl DefinitionSession for SqlLease {
    fn load(&self) -> Result<DefinitionSnapshot> {
        let (reply, result) = mpsc::sync_channel(0);
        self.commands
            .send(Work::Load(reply))
            .map_err(|_| failure("definitions SQL session closed"))?;
        result.recv_timeout(TIMEOUT + Duration::from_secs(1))?
    }
    fn save(&mut self, snapshot: &DefinitionSnapshot) -> Result<()> {
        snapshot.validate()?;
        let text = serde_json::to_string(snapshot)?;
        if text.len() > MAX_SNAPSHOT {
            return Err(failure("definition state exceeds size limit"));
        }
        let (reply, result) = mpsc::sync_channel(0);
        self.commands
            .send(Work::Save(text, reply))
            .map_err(|_| failure("definitions SQL session closed"))?;
        result.recv_timeout(TIMEOUT + Duration::from_secs(1))?
    }
}

impl Drop for SqlLease {
    fn drop(&mut self) {
        let (reply, result) = mpsc::sync_channel(0);
        if self.commands.send(Work::Close(reply)).is_ok() {
            let _ = result.recv_timeout(TIMEOUT + Duration::from_secs(1));
        }
    }
}

fn sql_worker(
    dialect: DefinitionDialect,
    url: &str,
    scope: &str,
    work: &Receiver<Work>,
    ready: &SyncSender<Result<()>>,
) {
    let runtime = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(_) => {
            let _ = ready.send(Err(failure("could not start definitions SQL session")));
            return;
        }
    };
    let mut lease = match runtime.block_on(bounded(Lease::acquire(dialect, url, scope))) {
        Ok(lease) => lease,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    if ready.send(Ok(())).is_ok() {
        while let Ok(command) = work.recv() {
            match command {
                Work::Load(reply) => {
                    let result = runtime.block_on(bounded(lease.load(scope)));
                    if reply.send(result).is_err() {
                        break;
                    }
                }
                Work::Save(state, reply) => {
                    let result = runtime.block_on(bounded(lease.save(scope, &state)));
                    if reply.send(result).is_err() {
                        break;
                    }
                }
                Work::Close(reply) => {
                    let result = runtime.block_on(bounded(lease.release(scope)));
                    let _ = reply.send(result);
                    return;
                }
            }
        }
    }
    let _ = runtime.block_on(bounded(lease.release(scope)));
}

async fn bounded<T>(f: impl std::future::Future<Output = Result<T>>) -> Result<T> {
    tokio::time::timeout(TIMEOUT, f)
        .await
        .map_err(|_| failure("definitions SQL timed out"))?
}

fn database_failure(_: sqlx::Error) -> Box<dyn std::error::Error + Send + Sync> {
    failure("definitions SQL operation failed; verify connection and explicit schema")
}

enum Lease {
    Postgres(PgConnection, i64),
    MySql(MySqlConnection, String),
    Sqlite(SqliteConnection, String),
}

impl Lease {
    async fn acquire(dialect: DefinitionDialect, url: &str, scope: &str) -> Result<Self> {
        match dialect {
            DefinitionDialect::Postgres => {
                let mut connection = PgConnection::connect(url).await.map_err(database_failure)?;
                let digest = Sha256::digest(format!("envai-definitions:{scope}"));
                let lock =
                    i64::from_be_bytes(digest[..8].try_into().expect("SHA-256 has 32 bytes"));
                let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
                    .bind(lock)
                    .fetch_one(&mut connection)
                    .await
                    .map_err(database_failure)?;
                if !acquired {
                    return Err(failure("definition scope is already locked"));
                }
                Ok(Self::Postgres(connection, lock))
            }
            DefinitionDialect::MySql => {
                let mut connection = MySqlConnection::connect(url)
                    .await
                    .map_err(database_failure)?;
                let count: i64 = sqlx::query_scalar("SELECT CAST(COUNT(*) AS SIGNED) FROM information_schema.columns WHERE TABLE_SCHEMA=DATABASE() AND TABLE_NAME IN ('envai_definition_state','envai_definition_locks') AND COLUMN_NAME='scope' AND DATA_TYPE='varbinary'")
                    .fetch_one(&mut connection).await.map_err(database_failure)?;
                if count != 2 {
                    return Err(failure(
                        "MySQL definitions scope columns must use VARBINARY",
                    ));
                }
                let owner = uuid::Uuid::new_v4().simple().to_string();
                let result =
                    sqlx::query("INSERT INTO envai_definition_locks(scope,owner) VALUES(?,?)")
                        .bind(scope.as_bytes())
                        .bind(&owner)
                        .execute(&mut connection)
                        .await;
                if let Err(e) = result {
                    return Err(
                        if e.as_database_error()
                            .is_some_and(sqlx::error::DatabaseError::is_unique_violation)
                        {
                            failure("definition scope is already locked")
                        } else {
                            database_failure(e)
                        },
                    );
                }
                Ok(Self::MySql(connection, owner))
            }
            DefinitionDialect::Sqlite => {
                let options = sqlx::sqlite::SqliteConnectOptions::from_str(url)
                    .map_err(database_failure)?
                    .create_if_missing(false);
                let mut connection = SqliteConnection::connect_with(&options)
                    .await
                    .map_err(database_failure)?;
                let owner = uuid::Uuid::new_v4().simple().to_string();
                let result =
                    sqlx::query("INSERT INTO envai_definition_locks(scope,owner) VALUES(?,?)")
                        .bind(scope)
                        .bind(&owner)
                        .execute(&mut connection)
                        .await;
                if let Err(e) = result {
                    return Err(
                        if e.as_database_error()
                            .is_some_and(sqlx::error::DatabaseError::is_unique_violation)
                        {
                            failure("definition scope is already locked")
                        } else {
                            database_failure(e)
                        },
                    );
                }
                Ok(Self::Sqlite(connection, owner))
            }
        }
    }

    async fn load(&mut self, scope: &str) -> Result<DefinitionSnapshot> {
        let json: Option<String> = match self {
            Self::Postgres(conn, _) => {
                sqlx::query_scalar(
                    "SELECT snapshot::text FROM envai_definition_state WHERE scope=$1",
                )
                .bind(scope)
                .fetch_optional(conn)
                .await
            }
            Self::MySql(conn, _) => {
                sqlx::query_scalar("SELECT snapshot FROM envai_definition_state WHERE scope=?")
                    .bind(scope.as_bytes())
                    .fetch_optional(conn)
                    .await
            }
            Self::Sqlite(conn, _) => {
                sqlx::query_scalar("SELECT snapshot FROM envai_definition_state WHERE scope=?")
                    .bind(scope)
                    .fetch_optional(conn)
                    .await
            }
        }
        .map_err(database_failure)?;
        let Some(json) = json else {
            return Ok(DefinitionSnapshot::default());
        };
        if json.len() > MAX_SNAPSHOT {
            return Err(failure("definition state exceeds size limit"));
        }
        let snapshot: DefinitionSnapshot = serde_json::from_value(unique_json(json.as_bytes())?)?;
        snapshot.validate()?;
        Ok(snapshot)
    }

    async fn save(&mut self, scope: &str, json: &str) -> Result<()> {
        match self {
            Self::Postgres(conn, _) => {
                sqlx::query("INSERT INTO envai_definition_state(scope,snapshot) VALUES($1,$2::text::jsonb) ON CONFLICT(scope) DO UPDATE SET snapshot=excluded.snapshot")
                    .bind(scope).bind(json).execute(conn).await.map_err(database_failure)?;
            }
            Self::MySql(conn, owner) => {
                let mut tx = conn.begin().await.map_err(database_failure)?;
                let held: Option<String> = sqlx::query(
                    "SELECT owner FROM envai_definition_locks WHERE scope=? FOR UPDATE",
                )
                .bind(scope.as_bytes())
                .fetch_optional(&mut *tx)
                .await
                .map_err(database_failure)?
                .map(|r| r.try_get(0))
                .transpose()
                .map_err(database_failure)?;
                if held.as_deref() != Some(owner.as_str()) {
                    return Err(failure("definitions lock ownership changed"));
                }
                sqlx::query("INSERT INTO envai_definition_state(scope,snapshot) VALUES(?,?) ON DUPLICATE KEY UPDATE snapshot=VALUES(snapshot)")
                    .bind(scope.as_bytes()).bind(json).execute(&mut *tx).await.map_err(database_failure)?;
                tx.commit().await.map_err(database_failure)?;
            }
            Self::Sqlite(conn, owner) => {
                let result = sqlx::query("INSERT INTO envai_definition_state(scope,snapshot) SELECT ?,? WHERE EXISTS(SELECT 1 FROM envai_definition_locks WHERE scope=? AND owner=?) ON CONFLICT(scope) DO UPDATE SET snapshot=excluded.snapshot")
                    .bind(scope).bind(json).bind(scope).bind(owner.as_str()).execute(conn).await.map_err(database_failure)?;
                if result.rows_affected() != 1 {
                    return Err(failure("definitions lock ownership changed"));
                }
            }
        }
        Ok(())
    }

    async fn release(&mut self, scope: &str) -> Result<()> {
        match self {
            Self::Postgres(conn, key) => {
                let released: bool = sqlx::query_scalar("SELECT pg_advisory_unlock($1)")
                    .bind(*key)
                    .fetch_one(conn)
                    .await
                    .map_err(database_failure)?;
                if !released {
                    return Err(failure("definitions advisory lock not owned"));
                }
            }
            Self::MySql(conn, owner) => {
                sqlx::query("DELETE FROM envai_definition_locks WHERE scope=? AND owner=?")
                    .bind(scope.as_bytes())
                    .bind(owner.as_str())
                    .execute(conn)
                    .await
                    .map_err(database_failure)?;
            }
            Self::Sqlite(conn, owner) => {
                sqlx::query("DELETE FROM envai_definition_locks WHERE scope=? AND owner=?")
                    .bind(scope)
                    .bind(owner.as_str())
                    .execute(conn)
                    .await
                    .map_err(database_failure)?;
            }
        }
        Ok(())
    }
}
