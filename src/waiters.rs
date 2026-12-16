use std::{future::Future, time::Duration};

use serde::de::DeserializeOwned;
use tokio::time::{sleep_until, timeout_at, Instant};

use crate::{
    models::{
        DetachedTaskSnapshot, ImageGenerationAcceptedRecord, ImageGenerationStatusRecord,
        TeamDelegationReceipt, TeamDelegationRequest, WikiOperation, WikiSource,
    },
    Client, Error, Operation, Params, Payload,
};

#[derive(Clone, Copy, Debug)]
pub struct PollOptions {
    pub interval: Duration,
    pub timeout: Duration,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WaitError {
    #[error("invalid polling bounds")]
    Bounds,
    #[error("deadline elapsed; remote outcome is unknown")]
    Timeout,
    #[error("server does not advertise {0}")]
    Capability(&'static str),
    #[error("inconsistent response: {0}")]
    Protocol(&'static str),
    #[error(transparent)]
    Request(#[from] Error),
}

struct Poll {
    interval: Duration,
    deadline: Instant,
}

impl Poll {
    fn new(options: PollOptions) -> Result<Self, WaitError> {
        if options.interval.is_zero() || options.timeout.is_zero() {
            return Err(WaitError::Bounds);
        }
        let deadline = Instant::now()
            .checked_add(options.timeout)
            .ok_or(WaitError::Bounds)?;
        Ok(Self {
            deadline,
            interval: options.interval,
        })
    }

    async fn attempt<T>(
        &self,
        future: impl Future<Output = Result<T, Error>>,
    ) -> Result<T, WaitError> {
        self.check_deadline()?;
        let result = timeout_at(self.deadline, future)
            .await
            .map_err(|_| WaitError::Timeout)?;
        self.check_deadline()?;
        Ok(result?)
    }

    fn check_deadline(&self) -> Result<(), WaitError> {
        if Instant::now() >= self.deadline {
            return Err(WaitError::Timeout);
        }
        Ok(())
    }

    async fn pause(&self) -> Result<(), WaitError> {
        let until = Instant::now()
            .checked_add(self.interval)
            .unwrap_or(self.deadline)
            .min(self.deadline);
        sleep_until(until).await;
        self.check_deadline()
    }
}

fn path_params<const N: usize>(entries: [(&str, &str); N]) -> Params {
    Params {
        path: entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
        ..Params::default()
    }
}

async fn get<T: DeserializeOwned>(
    client: &Client,
    op: Operation,
    params: Params,
    poll: &Poll,
) -> Result<T, WaitError> {
    poll.attempt(client.json(op, params, Payload::None)).await
}

async fn feature(client: &Client, name: &'static str, poll: &Poll) -> Result<(), WaitError> {
    let features = poll.attempt(client.native_task_features()).await?;
    if !features.iter().any(|f| f == name) {
        return Err(WaitError::Capability(name));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub struct DelegatedJobIdentity<'a> {
    pub receipt: &'a TeamDelegationReceipt,
    pub request: Option<&'a TeamDelegationRequest>,
}

enum TaskScope<'a> {
    Independent(&'a str),
    Delegated {
        target: &'a str,
        origin: Option<&'a str>,
    },
}

fn check_identity(
    snapshot: &DetachedTaskSnapshot,
    task_id: &str,
    scope: &TaskScope<'_>,
) -> Result<bool, WaitError> {
    if snapshot.task_id != task_id {
        return Err(WaitError::Protocol(match scope {
            TaskScope::Independent(_) => "independent job snapshot changed execution identity",
            TaskScope::Delegated { .. } => "task snapshot changed delegated job identity",
        }));
    }
    match scope {
        TaskScope::Independent(chat_id)
            if snapshot.target_chat_id.as_deref() != Some(chat_id)
                || !snapshot.origin_turn_id.is_empty() =>
        {
            return Err(WaitError::Protocol(
                "independent job snapshot changed execution identity",
            ));
        }
        TaskScope::Delegated { target, origin }
            if snapshot
                .target_chat_id
                .as_deref()
                .is_some_and(|id| id != *target)
                || snapshot.origin_turn_id.is_empty()
                || origin.is_some_and(|id| id != snapshot.origin_turn_id) =>
        {
            return Err(WaitError::Protocol(
                "task snapshot changed delegated job identity",
            ));
        }
        _ => {}
    }
    match snapshot.status.as_str() {
        "completed" | "failed" | "cancelled" => Ok(true),
        "running" => Ok(false),
        _ => Err(WaitError::Protocol("unknown task status")),
    }
}

impl Client {
    /// Observe an independent job, without admitting, retrying or cancelling work.
    pub async fn wait_independent_job(
        &self,
        execution_chat_id: &str,
        task_id: &str,
        options: PollOptions,
    ) -> Result<DetachedTaskSnapshot, WaitError> {
        if execution_chat_id.is_empty() || task_id.is_empty() {
            return Err(WaitError::Protocol("missing execution chat or task id"));
        }
        let poll = Poll::new(options)?;
        feature(self, "independent_jobs", &poll).await?;
        self.wait_owned_task(
            execution_chat_id,
            task_id,
            TaskScope::Independent(execution_chat_id),
            &poll,
        )
        .await
    }

    /// Observe a previously admitted delegated job under the original receipt.
    pub async fn resume_delegated_job(
        &self,
        chat_id: &str,
        task_id: &str,
        identity: DelegatedJobIdentity<'_>,
        options: PollOptions,
    ) -> Result<DetachedTaskSnapshot, WaitError> {
        if chat_id.is_empty()
            || task_id.is_empty()
            || identity.receipt.task_id != task_id
            || identity.receipt.target_chat_id.is_empty()
        {
            return Err(WaitError::Protocol("invalid delegated job receipt"));
        }
        let poll = Poll::new(options)?;
        feature(self, "delegated_job_lifecycle", &poll).await?;
        self.wait_owned_task(
            chat_id,
            task_id,
            TaskScope::Delegated {
                target: &identity.receipt.target_chat_id,
                origin: identity.request.map(|r| r.origin_turn_id.as_str()),
            },
            &poll,
        )
        .await
    }

    async fn wait_owned_task(
        &self,
        chat_id: &str,
        task_id: &str,
        scope: TaskScope<'_>,
        poll: &Poll,
    ) -> Result<DetachedTaskSnapshot, WaitError> {
        loop {
            let mut params = path_params([("chat_id", chat_id), ("task_id", task_id)]);
            params
                .headers
                .insert("X-Envai-Extensions".into(), "native-tasks-v1".into());
            let raw = poll.attempt(self.native_task_snapshot_raw(params)).await?;
            if matches!(scope, TaskScope::Independent(_)) && raw.get("origin_turn_id").is_none() {
                return Err(WaitError::Protocol(
                    "origin_turn_id must be present and empty",
                ));
            }
            let snapshot = serde_json::from_value(raw.clone())
                .map_err(|_| WaitError::Protocol("invalid native response"))?;
            let terminal = check_identity(&snapshot, task_id, &scope)?;
            crate::contract::validate_schema("DetachedTaskSnapshot", &raw)
                .map_err(|_| WaitError::Protocol("invalid native response"))?;
            if terminal {
                poll.check_deadline()?;
                return Ok(snapshot);
            }
            poll.pause().await?;
        }
    }

    /// Observe Wiki conversion without starting processing or retrying operations.
    pub async fn wait_for_source(
        &self,
        workspace_id: &str,
        file_id: &str,
        options: PollOptions,
    ) -> Result<WikiSource, WaitError> {
        let poll = Poll::new(options)?;
        loop {
            let source: WikiSource = get(
                self,
                Operation::GetWikiSource,
                path_params([("workspace_id", workspace_id), ("file_id", file_id)]),
                &poll,
            )
            .await?;
            if source.workspace_id != workspace_id || source.file_id != file_id {
                return Err(WaitError::Protocol("source identity mismatch"));
            }
            let terminal = matches!(source.lifecycle.as_str(), "deleted" | "deleting" | "outbox")
                || match source.conversion.status.as_str() {
                    "completed" => true,
                    "not_required" => matches!(source.lifecycle.as_str(), "inbox" | "raw"),
                    "failed" => !source.conversion.recoverable.unwrap_or(false),
                    _ => false,
                };
            if terminal {
                poll.check_deadline()?;
                return Ok(source);
            }
            poll.pause().await?;
        }
    }

    pub async fn wait_for_wiki_operation(
        &self,
        workspace_id: &str,
        operation_id: &str,
        options: PollOptions,
    ) -> Result<WikiOperation, WaitError> {
        let poll = Poll::new(options)?;
        loop {
            let operation: WikiOperation = get(
                self,
                Operation::GetWikiOperation,
                path_params([
                    ("workspace_id", workspace_id),
                    ("operation_id", operation_id),
                ]),
                &poll,
            )
            .await?;
            if operation.workspace_id != workspace_id || operation.operation_id != operation_id {
                return Err(WaitError::Protocol("wiki operation identity mismatch"));
            }
            if matches!(operation.status.as_str(), "completed" | "failed") {
                poll.check_deadline()?;
                return Ok(operation);
            }
            poll.pause().await?;
        }
    }

    /// Admit once and observe by record id. Never follow a response URL or retry admission.
    pub async fn generate_and_wait(
        &self,
        params: Params,
        request: crate::models::ImageGenerationRequest,
        options: PollOptions,
    ) -> Result<ImageGenerationStatusRecord, WaitError> {
        let poll = Poll::new(options)?;
        let receipt: ImageGenerationAcceptedRecord = poll
            .attempt(self.json(
                Operation::CreateImageGeneration,
                params,
                Payload::json(request)?,
            ))
            .await?;
        if receipt.id.is_empty() {
            return Err(WaitError::Protocol("missing image record identity"));
        }
        self.poll_image(&receipt.id, &poll).await
    }

    pub async fn wait_for_image(
        &self,
        record_id: &str,
        options: PollOptions,
    ) -> Result<ImageGenerationStatusRecord, WaitError> {
        let poll = Poll::new(options)?;
        self.poll_image(record_id, &poll).await
    }

    async fn poll_image(
        &self,
        record_id: &str,
        poll: &Poll,
    ) -> Result<ImageGenerationStatusRecord, WaitError> {
        loop {
            let record: ImageGenerationStatusRecord = get(
                self,
                Operation::GetImageGeneration,
                path_params([("record", record_id)]),
                poll,
            )
            .await?;
            if record.id != record_id {
                return Err(WaitError::Protocol("image record identity mismatch"));
            }
            match record.status.as_str() {
                "succeeded" | "failed" | "cancelled" => {
                    poll.check_deadline()?;
                    return Ok(record);
                }
                "accepted" | "queued" | "processing" | "submitted" => poll.pause().await?,
                _ => return Err(WaitError::Protocol("unknown image lifecycle status")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn snapshot(origin: &str, target: Option<&str>, status: &str) -> DetachedTaskSnapshot {
        serde_json::from_value(json!({
            "task_id": "job",
            "origin_turn_id": origin,
            "target_chat_id": target,
            "status": status
        }))
        .unwrap()
    }

    #[test]
    fn enforces_independent_identity_and_terminal_states() {
        let scope = TaskScope::Independent("exec");
        assert!(!check_identity(&snapshot("", Some("exec"), "running"), "job", &scope).unwrap());
        assert!(check_identity(&snapshot("", Some("exec"), "failed"), "job", &scope).unwrap());
        for invalid in [
            snapshot("turn", Some("exec"), "completed"),
            snapshot("", Some("other"), "completed"),
            snapshot("", None, "completed"),
            snapshot("", Some("exec"), "future"),
        ] {
            assert!(check_identity(&invalid, "job", &scope).is_err());
        }
    }

    #[test]
    fn delegated_receipt_fixes_target_and_optional_origin() {
        let scope = TaskScope::Delegated {
            target: "exec",
            origin: Some("turn"),
        };
        assert!(check_identity(&snapshot("turn", None, "completed"), "job", &scope).unwrap());
        assert!(
            check_identity(&snapshot("turn", Some("wrong"), "completed"), "job", &scope).is_err()
        );
        assert!(check_identity(&snapshot("other", None, "completed"), "job", &scope).is_err());
    }

    #[tokio::test]
    async fn expired_wait_does_not_start_a_request() {
        let expired = Poll {
            interval: Duration::from_secs(1),
            deadline: Instant::now(),
        };
        let request = async { panic!("expired waiter polled a request") };
        assert!(matches!(
            expired.attempt::<()>(request).await,
            Err(WaitError::Timeout)
        ));
    }
}
