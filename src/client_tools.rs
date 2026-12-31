use crate::{
    models::ToolOutputRequest,
    signatures::{SignatureError, ToolRequest, ToolVerifier},
    wire::WireEvent,
    Client, Error, Params,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::sync::Semaphore;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallIdentity {
    pub chat_id: String,
    pub turn_id: String,
    pub task_id: Option<String>,
    pub call_id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallState {
    Claimed,
    Submitted,
    Resolved,
    Ambiguous,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ToolError {
    #[error("client tool signature could not be verified")]
    Signature(#[from] SignatureError),
    #[error("tool API failed")]
    Client(#[from] Error),
    #[error("client tool protocol violation: {0}")]
    Protocol(&'static str),
    #[error("call state could not be saved")]
    Store,
    #[error("client tool timed out; its outcome is uncertain")]
    Timeout,
}

/// Custom durable implementations must claim atomically across processes and never
/// make an ambiguous or submitted call available for execution again.
pub trait CallStore: Send + Sync {
    fn claim(&self, id: &CallIdentity) -> Result<bool, ToolError>;
    fn record(&self, id: &CallIdentity, state: CallState) -> Result<(), ToolError>;
}

#[derive(Default)]
pub struct MemoryCallStore(Mutex<HashMap<CallIdentity, CallState>>);

impl CallStore for MemoryCallStore {
    fn claim(&self, id: &CallIdentity) -> Result<bool, ToolError> {
        use std::collections::hash_map::Entry;
        let mut calls = self.0.lock().map_err(|_| ToolError::Store)?;
        match calls.entry(id.clone()) {
            Entry::Occupied(_) => Ok(false),
            Entry::Vacant(slot) => {
                slot.insert(CallState::Claimed);
                Ok(true)
            }
        }
    }

    fn record(&self, id: &CallIdentity, state: CallState) -> Result<(), ToolError> {
        let mut calls = self.0.lock().map_err(|_| ToolError::Store)?;
        let current = calls.get_mut(id).ok_or(ToolError::Store)?;
        *current = state;
        Ok(())
    }
}

pub struct ToolInvocation {
    pub identity: CallIdentity,
    pub arguments: Value,
}
pub struct ToolResult {
    pub output: String,
    pub is_error: bool,
    pub pii_fields: Option<Vec<String>>,
}

impl ToolResult {
    pub fn json(value: impl Serialize) -> Result<Self, serde_json::Error> {
        Ok(Self {
            output: serde_json::to_string(&value)?,
            is_error: false,
            pii_fields: None,
        })
    }

    /// Opt in to optional output paths for this result only.
    pub fn with_pii_fields(mut self, paths: Vec<String>) -> Self {
        self.pii_fields = Some(paths);
        self
    }

    fn failure(code: &'static str) -> Self {
        Self {
            output: json!({"code":code}).to_string(),
            is_error: true,
            pii_fields: None,
        }
    }
}

type Handler =
    dyn Fn(ToolInvocation) -> Pin<Box<dyn Future<Output = ToolResult> + Send>> + Send + Sync;

struct Definition {
    schema: jsonschema::Validator,
    timeout: Duration,
    handler: Box<Handler>,
}

#[derive(Default)]
pub struct ToolRegistry(HashMap<String, Definition>);

impl ToolRegistry {
    pub fn add<F, Fut>(
        &mut self,
        name: &str,
        schema: &Value,
        timeout: Duration,
        handler: F,
    ) -> Result<(), ToolError>
    where
        F: Fn(ToolInvocation) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ToolResult> + Send + 'static,
    {
        if name.is_empty()
            || name.len() > 128
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            || timeout.is_zero()
            || self.0.contains_key(name)
        {
            return Err(ToolError::Protocol(
                "invalid or duplicate local tool definition",
            ));
        }
        let schema = jsonschema::validator_for(schema)
            .map_err(|_| ToolError::Protocol("invalid local tool argument schema"))?;
        self.0.insert(
            name.into(),
            Definition {
                schema,
                timeout,
                handler: Box::new(move |invocation| Box::pin(handler(invocation))),
            },
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToolOutcome {
    Resolved,
    AlreadyClaimed,
}

pub struct ToolRunner<S> {
    client: Client,
    verifier: ToolVerifier,
    registry: ToolRegistry,
    store: Arc<S>,
    slots: Semaphore,
}

impl<S: CallStore> ToolRunner<S> {
    pub fn new(
        client: Client,
        registry: ToolRegistry,
        store: Arc<S>,
        max_concurrent: usize,
    ) -> Result<Self, ToolError> {
        if max_concurrent == 0 || max_concurrent > 1024 {
            return Err(ToolError::Protocol("invalid client tool concurrency limit"));
        }
        Ok(Self {
            verifier: ToolVerifier::new(client.clone(), Duration::from_secs(300)),
            client,
            registry,
            store,
            slots: Semaphore::new(max_concurrent),
        })
    }

    pub async fn handle_scoped(
        &self,
        envelope: &Value,
        expected_chat_id: &str,
        expected_turn_id: &str,
    ) -> Result<ToolOutcome, ToolError> {
        let event = WireEvent::decode(envelope)?;
        let request = self
            .verifier
            .verify_scoped(envelope, expected_chat_id, expected_turn_id)
            .await?;
        self.execute(event, request, None).await
    }

    /// Use only for routes whose contract explicitly retains the legacy proof.
    pub async fn handle_legacy(
        &self,
        envelope: &Value,
        expected_chat_id: &str,
    ) -> Result<ToolOutcome, ToolError> {
        let event = WireEvent::decode(envelope)?;
        if event.kind != "agent.tool.request"
            || event.chat_id != expected_chat_id
            || event.turn_id.is_none()
        {
            return Err(ToolError::Protocol("tool request does not match the chat"));
        }
        let request: ToolRequest =
            serde_json::from_value(event.data.clone()).map_err(Error::from)?;
        self.verifier.verify_legacy(&request).await?;
        self.execute(event, request, None).await
    }

    /// Handle a tool request from the authenticated native task event stream.
    /// The caller checks the selected chat, task and origin before dispatch.
    pub async fn handle_task_event(
        &self,
        envelope: &Value,
        chat_id: &str,
        task_id: &str,
        origin_turn_id: &str,
    ) -> Result<ToolOutcome, ToolError> {
        let mut event = WireEvent::decode(envelope)?;
        let task = event
            .task_event()
            .ok_or(ToolError::Protocol("missing task event wrapper"))?;
        if event.chat_id != chat_id
            || task.task_id != task_id
            || task.origin_turn_id != origin_turn_id
            || task.inner_kind != "agent.tool.request"
            || task_id.is_empty()
            || origin_turn_id.is_empty()
        {
            return Err(ToolError::Protocol(
                "tool request does not match the selected task",
            ));
        }
        let request: ToolRequest =
            serde_json::from_value(task.inner_data.clone()).map_err(Error::from)?;
        self.verifier.verify_legacy(&request).await?;
        event.turn_id = Some(origin_turn_id.to_string());
        self.execute(event, request, Some(task_id.to_string()))
            .await
    }

    async fn execute(
        &self,
        event: WireEvent,
        request: ToolRequest,
        task_id: Option<String>,
    ) -> Result<ToolOutcome, ToolError> {
        let identity = CallIdentity {
            chat_id: event.chat_id,
            turn_id: event
                .turn_id
                .ok_or(ToolError::Protocol("missing tool turn"))?,
            task_id,
            call_id: request.call_id,
        };
        let _slot = self.slots.acquire().await.map_err(|_| ToolError::Store)?;
        if !self.store.claim(&identity)? {
            return Ok(ToolOutcome::AlreadyClaimed);
        }
        let result = match self.registry.0.get(&request.tool_name) {
            None => ToolResult::failure("unknown_tool"),
            Some(tool) if !tool.schema.is_valid(&request.args) => {
                ToolResult::failure("invalid_tool_arguments")
            }
            Some(tool) => {
                let future = (tool.handler)(ToolInvocation {
                    identity: identity.clone(),
                    arguments: request.args,
                });
                match tokio::time::timeout(tool.timeout, future).await {
                    Ok(result) if !result.output.is_empty() && result.output.len() <= 131072 => {
                        result
                    }
                    Ok(_) => ToolResult::failure("invalid_tool_output"),
                    Err(_) => {
                        self.store.record(&identity, CallState::Ambiguous)?;
                        return Err(ToolError::Timeout);
                    }
                }
            }
        };
        self.store.record(&identity, CallState::Submitted)?;
        let mut params = Params {
            path: [("chat_id".into(), identity.chat_id.clone())].into(),
            ..Default::default()
        };
        if identity.task_id.is_some() {
            params
                .headers
                .insert("X-Envai-Extensions".into(), "native-tasks-v1".into());
        }
        let outcome = self
            .client
            .resolve_chat_tool(
                params,
                ToolOutputRequest {
                    call_id: identity.call_id.clone(),
                    output: result.output,
                    is_error: Some(result.is_error),
                    pii_fields: result.pii_fields,
                },
            )
            .await;
        let resolved = outcome.is_ok()
            || matches!(&outcome, Err(Error::Api { status: 409, code, .. }) if code == "tool_already_resolved");
        self.store.record(
            &identity,
            if resolved {
                CallState::Resolved
            } else {
                CallState::Ambiguous
            },
        )?;
        outcome
            .map(|_| ToolOutcome::Resolved)
            .map_err(ToolError::Client)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_claim_is_not_available_after_uncertain_delivery() {
        let store = MemoryCallStore::default();
        let id = CallIdentity {
            chat_id: "a".into(),
            turn_id: "b".into(),
            task_id: None,
            call_id: "c".into(),
        };
        assert!(store.claim(&id).unwrap());
        store.record(&id, CallState::Submitted).unwrap();
        store.record(&id, CallState::Ambiguous).unwrap();
        assert!(!store.claim(&id).unwrap());
    }
}
