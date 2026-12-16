use crate::{
    client_tools::{CallStore, ToolError, ToolOutcome, ToolRunner},
    models::{DetachedTaskSnapshot, TeamDelegationReceipt, TeamDelegationRequest},
    waiters::{DelegatedJobIdentity, PollOptions, WaitError},
    wire::WireEvent,
    Client, Error, Event, EventStream, Operation, Params,
};
use futures_util::{stream::FuturesUnordered, StreamExt};
use serde_json::Value;
use std::{future::Future, pin::Pin, time::Duration};
use tokio::time::{timeout, timeout_at, Instant};

const MAX_REPLAY_BYTES: usize = 16 * 1024 * 1024;
const MAX_REPLAY_FRAMES: usize = 16_384;
const MAX_DUPLICATE_FRAMES: usize = 1024;
const MAX_RUNNING_TOOLS: usize = 16;

/// Options for a native execution-chat stream. `after` is an already reconciled cursor.
#[derive(Clone, Copy, Debug)]
pub struct BackgroundOptions {
    pub after: i64,
    pub live_timeout: Duration,
    pub poll: PollOptions,
}

impl Default for BackgroundOptions {
    fn default() -> Self {
        Self {
            after: 0,
            live_timeout: Duration::from_secs(30),
            poll: PollOptions {
                interval: Duration::from_millis(250),
                timeout: Duration::from_secs(120),
            },
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BackgroundFailure {
    #[error("invalid background session bounds")]
    Bounds,
    #[error("server did not advertise detached_background")]
    Capability,
    #[error("background stream or job deadline elapsed")]
    Timeout,
    #[error("execution chat stream ended")]
    Closed,
    #[error("background protocol inconsistency: {0}")]
    Protocol(&'static str),
    #[error("execution chat stream has a gap: expected {expected}, received {received}")]
    Gap { expected: i64, received: i64 },
    #[error("background replay exceeds reconciliation limit")]
    ReplayLimit,
    #[error("delegated job receipt refers to already replayed work; observe and reconcile it separately")]
    ReplayedReceipt,
    #[error("background request failed")]
    Client(#[from] Error),
    #[error("background outcome could not be read")]
    Wait(#[from] WaitError),
    #[error("authorized live tool callback failed")]
    Tool(#[from] ToolError),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum BackgroundError {
    #[error("delegated job was not admitted")]
    BeforeAdmission(#[source] BackgroundFailure),
    #[error("delegated job outcome is unknown; inspect the original event ID and receipt before retrying")]
    Unknown {
        receipt: Option<Box<TeamDelegationReceipt>>,
        #[source]
        cause: BackgroundFailure,
    },
}

/// A typed view of a live request, not proof of authenticity.
/// Verify its signature with the existing signed tool runner before execution.
pub struct LiveToolRequest {
    envelope: Value,
    source_wrapper: Option<Value>,
    chat_id: String,
    turn_id: String,
    task_id: Option<String>,
}

impl LiveToolRequest {
    /// Returns the original signed payload in an ordinary event envelope.
    /// If this was task-wrapped, the root event also carries the task_id as routing metadata.
    pub fn envelope(&self) -> &Value {
        &self.envelope
    }
    pub fn chat_id(&self) -> &str {
        &self.chat_id
    }
    pub fn turn_id(&self) -> &str {
        &self.turn_id
    }
    pub fn task_id(&self) -> Option<&str> {
        self.task_id.as_deref()
    }

    /// The original task wrapper, when present; not a replayed event.
    pub fn task_wrapper(&self) -> Option<&Value> {
        self.source_wrapper.as_ref()
    }

    /// Use the signed runner. Direct requests require scoped proof; task wrappers
    /// take the documented detached verification path of the supplied runner.
    pub async fn dispatch<S: CallStore>(
        self,
        runner: &ToolRunner<S>,
    ) -> Result<ToolOutcome, ToolError> {
        match (self.task_wrapper(), self.task_id()) {
            (Some(wrapper), Some(task_id)) => {
                runner
                    .handle_task_event(wrapper, self.chat_id(), task_id, self.turn_id())
                    .await
            }
            (None, None) => {
                runner
                    .handle_scoped(self.envelope(), self.chat_id(), self.turn_id())
                    .await
            }
            _ => Err(ToolError::Protocol("invalid live tool routing metadata")),
        }
    }
}

/// Implement via a signature-verifying client-tool runner. The helper does not execute tools itself.
pub type BackgroundToolFuture =
    Pin<Box<dyn Future<Output = Result<(), ToolError>> + Send + 'static>>;
pub type BackgroundToolCallback = dyn Fn(LiveToolRequest) -> BackgroundToolFuture + Send + Sync;

/// Live events for one authorized execution chat. Dropping closes only the local stream.
pub struct BackgroundSession {
    stream: EventStream,
    chat: String,
    cursor: i64,
    duplicate_frames: usize,
    replayed_turns: std::collections::BTreeSet<String>,
    closed: bool,
}

impl BackgroundSession {
    pub fn cursor(&self) -> i64 {
        self.cursor
    }

    /// Returns history-free ordered events. A gap or bad envelope closes the stream;
    /// reconnect explicitly from the saved cursor and reconcile pending work through the API.
    pub async fn next_live(&mut self) -> Result<Option<Event>, BackgroundFailure> {
        if self.closed {
            return Ok(None);
        }
        loop {
            let item = match self.stream.next().await {
                Some(Ok(item)) => item,
                Some(Err(e)) => {
                    self.close();
                    return Err(e.into());
                }
                None => {
                    self.close();
                    return Ok(None);
                }
            };
            let event = match self.accept(&item) {
                Ok(event) => event,
                Err(err) => {
                    self.close();
                    return Err(err);
                }
            };
            if event.is_some_and(|event| event.kind != "ping") {
                return Ok(Some(item));
            }
        }
    }

    /// Stop local observation only; this does not send remote cancellation.
    pub fn close(&mut self) {
        self.closed = true;
        self.stream = Box::pin(futures_util::stream::empty());
    }

    fn accept(&mut self, item: &Event) -> Result<Option<WireEvent>, BackgroundFailure> {
        let wire = WireEvent::decode(&item.data)?;
        if wire.v != 3 || wire.chat_id != self.chat || wire.kind != item.kind {
            return Err(BackgroundFailure::Protocol(
                "invalid native execution-chat event scope",
            ));
        }
        if wire.kind == "ping" {
            return Ok(Some(wire));
        }
        if wire.seq <= self.cursor {
            self.duplicate_frames += 1;
            if self.duplicate_frames > MAX_DUPLICATE_FRAMES {
                return Err(BackgroundFailure::ReplayLimit);
            }
            return Ok(None);
        }
        let expected = self
            .cursor
            .checked_add(1)
            .ok_or(BackgroundFailure::Protocol("invalid cursor"))?;
        if wire.seq != expected {
            return Err(BackgroundFailure::Gap {
                expected,
                received: wire.seq,
            });
        }
        self.cursor = wire.seq;
        self.duplicate_frames = 0;
        Ok(Some(wire))
    }

    async fn wait_live(&mut self) -> Result<(), BackgroundFailure> {
        let mut bytes = 0usize;
        for _ in 0..MAX_REPLAY_FRAMES {
            let item = self
                .stream
                .next()
                .await
                .ok_or(BackgroundFailure::Closed)??;
            bytes =
                bytes.saturating_add(serde_json::to_vec(&item.data).map_err(Error::from)?.len());
            if bytes > MAX_REPLAY_BYTES {
                return Err(BackgroundFailure::ReplayLimit);
            }
            if let Some(wire) = self.accept(&item)? {
                if wire.kind == "ping" {
                    return Ok(());
                }
                if let Some(wrapped) = wire.task_event() {
                    self.replayed_turns.insert(wrapped.origin_turn_id.into());
                }
                if let Some(turn_id) = wire.turn_id {
                    self.replayed_turns.insert(turn_id);
                }
            }
        }
        Err(BackgroundFailure::ReplayLimit)
    }
}

fn scoped_tool(item: &Event, turn: &str) -> Result<Option<LiveToolRequest>, BackgroundFailure> {
    let wire = WireEvent::decode(&item.data)?;
    if wire.kind == "agent.tool.request" && wire.turn_id.as_deref() == Some(turn) {
        return Ok(Some(LiveToolRequest {
            envelope: item.data.clone(),
            source_wrapper: None,
            chat_id: wire.chat_id,
            turn_id: turn.into(),
            task_id: None,
        }));
    }
    let Some(wrapped) = wire.task_event() else {
        return Ok(None);
    };
    if wrapped.inner_kind != "agent.tool.request" || wrapped.origin_turn_id != turn {
        return Ok(None);
    }
    if wrapped.task_id.is_empty() || wire.turn_id.as_deref().is_some_and(|id| id != turn) {
        return Err(BackgroundFailure::Protocol("mismatched wrapped tool scope"));
    }
    let mut envelope = item.data.clone();
    let obj = envelope
        .as_object_mut()
        .ok_or(BackgroundFailure::Protocol("invalid wrapped event"))?;
    obj.insert("data".into(), wrapped.inner_data.clone());
    obj.insert("turn_id".into(), Value::from(turn));
    obj.insert("type".into(), Value::from(wrapped.inner_kind));
    obj.insert("task_id".into(), Value::from(wrapped.task_id));
    WireEvent::decode(&envelope)?;
    let task_id = wrapped.task_id.to_owned();
    Ok(Some(LiveToolRequest {
        envelope,
        source_wrapper: Some(item.data.clone()),
        chat_id: wire.chat_id,
        turn_id: turn.into(),
        task_id: Some(task_id),
    }))
}

fn params(chat: &str) -> Params {
    Params {
        path: [("chat_id".into(), chat.into())].into(),
        headers: [("X-Envai-Extensions".into(), "native-tasks-v1".into())].into(),
        ..Params::default()
    }
}

impl Client {
    /// Subscribe and wait for the first native live barrier, dropping all replayed effects.
    pub async fn open_background_session(
        &self,
        chat: &str,
        options: BackgroundOptions,
    ) -> Result<BackgroundSession, BackgroundFailure> {
        if chat.is_empty() || options.after < 0 || options.live_timeout.is_zero() {
            return Err(BackgroundFailure::Bounds);
        }
        timeout(options.live_timeout, async {
            if !self
                .native_task_features()
                .await?
                .iter()
                .any(|f| f == "detached_background")
            {
                return Err(BackgroundFailure::Capability);
            }
            let mut p = params(chat);
            if options.after > 0 {
                p.query
                    .insert("after".into(), vec![options.after.to_string()]);
            }
            let stream = self.events(Operation::StreamChatEvents, p).await?;
            let mut session = BackgroundSession {
                stream,
                chat: chat.into(),
                cursor: options.after,
                duplicate_frames: 0,
                replayed_turns: Default::default(),
                closed: false,
            };
            session.wait_live().await?;
            Ok(session)
        })
        .await
        .map_err(|_| BackgroundFailure::Timeout)?
    }

    /// Subscribe before admitting exactly once, then reconcile the exact origin task.
    /// Polling and live callbacks stop locally on error, cancellation or deadline.
    pub async fn run_delegated_job(
        &self,
        origin_chat: &str,
        request: TeamDelegationRequest,
        options: BackgroundOptions,
        tools: Option<&BackgroundToolCallback>,
    ) -> Result<DetachedTaskSnapshot, BackgroundError> {
        let before = BackgroundError::BeforeAdmission;
        if origin_chat.is_empty()
            || request.target_chat_id.is_empty()
            || request.origin_turn_id.is_empty()
            || request.event_id.is_empty()
            || options.after != 0
            || options.poll.interval.is_zero()
            || options.poll.timeout.is_zero()
        {
            return Err(before(BackgroundFailure::Bounds));
        }
        let deadline = Instant::now()
            .checked_add(options.poll.timeout)
            .ok_or_else(|| before(BackgroundFailure::Bounds))?;
        let mut session = timeout_at(
            deadline,
            self.open_background_session(&request.target_chat_id, options),
        )
        .await
        .map_err(|_| before(BackgroundFailure::Timeout))?
        .map_err(before)?;
        let receipt = timeout_at(
            deadline,
            self.delegate_to_team(params(origin_chat), request.clone()),
        )
        .await
        .map_err(|_| BackgroundError::Unknown {
            receipt: None,
            cause: BackgroundFailure::Timeout,
        })?
        .map_err(|e| BackgroundError::Unknown {
            receipt: None,
            cause: e.into(),
        })?;
        let unknown = |cause| BackgroundError::Unknown {
            receipt: Some(Box::new(receipt.clone())),
            cause,
        };
        if receipt.target_chat_id != request.target_chat_id
            || receipt.task_id.is_empty()
            || receipt.turn_id.is_empty()
        {
            return Err(unknown(BackgroundFailure::Protocol(
                "delegation receipt identity mismatch",
            )));
        }
        let mut pending = FuturesUnordered::new();
        let poll = PollOptions {
            timeout: deadline.saturating_duration_since(Instant::now()),
            ..options.poll
        };
        let resuming = self.resume_delegated_job(
            origin_chat,
            &receipt.task_id,
            DelegatedJobIdentity {
                receipt: &receipt,
                request: Some(&request),
            },
            poll,
        );
        tokio::pin!(resuming);
        let replayed = session.replayed_turns.contains(&receipt.turn_id);
        let result = timeout_at(deadline, async {
            loop {
                tokio::select! {
                    biased;
                    result = &mut resuming => return Ok(result?),
                    Some(outcome) = pending.next(), if !pending.is_empty() => outcome?,
                    event = session.next_live(), if pending.len() < MAX_RUNNING_TOOLS => {
                        let event = event?.ok_or(BackgroundFailure::Closed)?;
                        if let Some(request) = scoped_tool(&event, &receipt.turn_id)? {
                            if replayed {
                                // Do not redo a handler on a duplicate admission even if the old
                                // turn emits a live copy of a replayed request.
                                return Err(BackgroundFailure::ReplayedReceipt);
                            }
                            if let Some(callback) = tools {
                                pending.push(callback(request));
                            }
                        }
                    }
                }
            }
        })
        .await
        .map_err(|_| unknown(BackgroundFailure::Timeout))?;
        result.map_err(unknown)
    }
}
