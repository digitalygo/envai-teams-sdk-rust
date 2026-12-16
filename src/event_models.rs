#![allow(non_camel_case_types, non_snake_case)]
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub v: i64,
    pub id: String,
    pub seq: i64,
    pub ts: String,
    pub chat_id: String,
    pub turn_id: serde_json::Value,
    pub agent: serde_json::Value,
    #[serde(rename = "type")]
    pub type_: String,
    pub data: serde_json::Value,
}

pub type Dictionary = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Agent {
    pub instance_id: String,
    pub name: String,
    pub role: String,
    pub parent_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Usage {
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_usd: Option<f64>,
    pub duration_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_ram_gb_ms: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::event_models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::event_models::UsageCost>>,
}

pub type ToolKind = String;

pub type Ping = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatTitleUpdated {
    pub title: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnStarted {
    pub turn_id: String,
    pub input: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachments: Option<Vec<crate::event_models::ChatAttachmentManifestEvent>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnCompleted {
    pub turn_id: String,
    pub usage: Box<crate::event_models::Usage>,
    pub cost: Option<f64>,
    pub chat_usage: Box<crate::event_models::Usage>,
    pub chat_cost: Option<f64>,
    pub finish_reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_delta: Option<Box<crate::event_models::Dictionary>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::event_models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::event_models::UsageCost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnCancelled {
    pub turn_id: String,
    pub reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_delta: Option<Box<crate::event_models::Dictionary>>,
    pub usage: Box<crate::event_models::Usage>,
    pub cost: Option<f64>,
    pub chat_usage: Box<crate::event_models::Usage>,
    pub chat_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::event_models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::event_models::UsageCost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnFailed {
    pub turn_id: String,
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anonymize: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_revision: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dictionary_delta: Option<Box<crate::event_models::Dictionary>>,
    pub usage: Box<crate::event_models::Usage>,
    pub cost: Option<f64>,
    pub chat_usage: Box<crate::event_models::Usage>,
    pub chat_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub billing: Option<Box<crate::event_models::BillingState>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_cost: Option<Box<crate::event_models::UsageCost>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnAnonymizationStarted {
    pub turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnAnonymizationFinished {
    pub turn_id: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnDictionaryDelta {
    pub turn_id: String,
    pub dictionary_delta: Box<crate::event_models::Dictionary>,
    pub dictionary_revision: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TurnSteered {
    pub turn_id: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_agent_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentStarted {
    pub name: String,
    pub role: String,
    pub model: String,
    pub parent_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentPlan {
    pub plan: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentTextDelta {
    pub delta: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentTextDone {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentReasoningDelta {
    pub delta: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentReasoningDone {
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentDelegated {
    pub child_instance_id: String,
    pub child_name: String,
    pub mode: String,
    pub title: String,
    pub task: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentToolStart {
    pub call_id: String,
    pub tool_name: String,
    pub kind: Box<crate::event_models::ToolKind>,
    pub args: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentToolDelta {
    pub call_id: String,
    pub delta: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentToolComplete {
    pub call_id: String,
    pub result: serde_json::Value,
    pub is_error: bool,
    pub usage: Box<crate::event_models::Usage>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentToolRequest {
    pub call_id: String,
    pub tool_name: String,
    pub kind: String,
    pub args: serde_json::Value,
    pub signature: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentToolResult {
    pub call_id: String,
    pub output: String,
    pub is_error: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentEscalate {
    pub escalation_id: String,
    pub agent_id: String,
    pub reason: String,
    pub tool_name: String,
    pub args: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentEscalationResult {
    pub escalation_id: String,
    pub approve: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentArtifact {
    pub artifact_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    pub name: String,
    pub media_type: String,
    pub size: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentArtifactMutation {
    pub artifact_id: String,
    pub path: String,
    pub operation: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentContextCompacting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_tokens: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentContextCompacted {
    pub new_context: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_tokens: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentDone {
    pub status: String,
    pub summary: String,
    pub usage: Box<crate::event_models::Usage>,
    pub duration_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentFailed {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApprovalRequest {
    pub approval_id: String,
    pub origin_agent_id: String,
    pub tool_name: String,
    pub args: serde_json::Value,
    pub reason: String,
    pub deadline: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApprovalResponse {
    pub approval_id: String,
    pub approve: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApprovalExpire {
    pub approval_id: String,
}

pub type Event = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingState {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CurrencyAmount {
    pub currency: String,
    pub amount: String,
}

pub type UsageCost = serde_json::Value;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatAttachmentManifestEvent {
    pub attachment_id: String,
    pub original_name: String,
    pub revision: i64,
    pub sha256: String,
    pub bytes: i64,
    pub conversion: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskStarted {
    pub task_id: String,
    pub origin_turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskEvent {
    pub task_id: String,
    pub origin_turn_id: String,
    pub event_type: String,
    pub event_payload: serde_json::Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskCompleted {
    pub task_id: String,
    pub origin_turn_id: String,
    pub status: String,
    pub output: String,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_turn_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskFailed {
    pub task_id: String,
    pub origin_turn_id: String,
    pub status: String,
    pub output: String,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_turn_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TaskCancelled {
    pub task_id: String,
    pub origin_turn_id: String,
    pub status: String,
    pub output: String,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_turn_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatDeliveryQueued {
    pub task_id: String,
    pub origin_turn_id: String,
    pub status: String,
    pub event_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatDeliveryDelivered {
    pub task_id: String,
    pub origin_turn_id: String,
    pub status: String,
    pub event_id: String,
    pub delivery_turn_id: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCronWakeup {
    pub cron_id: String,
    pub occurrence_id: String,
    pub scheduled_at: String,
    pub delivered_at: String,
    pub prompt: String,
    pub target_mode: String,
    pub dispatch_mode: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingLimitReached {
    pub reason: String,
    pub scope: String,
    pub currency: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reset_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BillingCreditExhausted {
    pub reason: String,
    pub scope: String,
    pub currency: String,
}
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum TypedPayload {
    Ping(Ping),
    ChatTitleUpdated(ChatTitleUpdated),
    TurnStarted(TurnStarted),
    TurnCompleted(TurnCompleted),
    TurnCancelled(TurnCancelled),
    TurnFailed(TurnFailed),
    TurnAnonymizationStarted(TurnAnonymizationStarted),
    TurnAnonymizationFinished(TurnAnonymizationFinished),
    TurnDictionaryDelta(TurnDictionaryDelta),
    TurnSteered(TurnSteered),
    AgentStarted(AgentStarted),
    AgentPlan(AgentPlan),
    AgentTextDelta(AgentTextDelta),
    AgentTextDone(AgentTextDone),
    AgentReasoningDelta(AgentReasoningDelta),
    AgentReasoningDone(AgentReasoningDone),
    AgentDelegated(AgentDelegated),
    AgentToolStart(AgentToolStart),
    AgentToolDelta(AgentToolDelta),
    AgentToolComplete(AgentToolComplete),
    AgentToolRequest(AgentToolRequest),
    AgentToolResult(AgentToolResult),
    AgentEscalate(AgentEscalate),
    AgentEscalationResult(AgentEscalationResult),
    AgentArtifact(AgentArtifact),
    AgentArtifactMutation(AgentArtifactMutation),
    AgentContextCompacting(AgentContextCompacting),
    AgentContextCompacted(AgentContextCompacted),
    AgentDone(AgentDone),
    AgentFailed(AgentFailed),
    ApprovalRequest(ApprovalRequest),
    ApprovalResponse(ApprovalResponse),
    ApprovalExpire(ApprovalExpire),
    TaskStarted(TaskStarted),
    TaskEvent(TaskEvent),
    TaskCompleted(TaskCompleted),
    TaskFailed(TaskFailed),
    TaskCancelled(TaskCancelled),
    ChatDeliveryQueued(ChatDeliveryQueued),
    ChatDeliveryDelivered(ChatDeliveryDelivered),
    ChatCronWakeup(ChatCronWakeup),
    BillingLimitReached(BillingLimitReached),
    BillingCreditExhausted(BillingCreditExhausted),
    Unknown(serde_json::Value),
}
impl TypedPayload {
    pub(crate) fn decode(kind: &str, data: &serde_json::Value) -> Result<Self, serde_json::Error> {
        Ok(match kind {
            "ping" => Self::Ping(serde_json::from_value(data.clone())?),
            "chat.title.updated" => Self::ChatTitleUpdated(serde_json::from_value(data.clone())?),
            "turn.started" => Self::TurnStarted(serde_json::from_value(data.clone())?),
            "turn.completed" => Self::TurnCompleted(serde_json::from_value(data.clone())?),
            "turn.cancelled" => Self::TurnCancelled(serde_json::from_value(data.clone())?),
            "turn.failed" => Self::TurnFailed(serde_json::from_value(data.clone())?),
            "turn.anonymization.started" => {
                Self::TurnAnonymizationStarted(serde_json::from_value(data.clone())?)
            }
            "turn.anonymization.finished" => {
                Self::TurnAnonymizationFinished(serde_json::from_value(data.clone())?)
            }
            "turn.dictionary.delta" => {
                Self::TurnDictionaryDelta(serde_json::from_value(data.clone())?)
            }
            "turn.steered" => Self::TurnSteered(serde_json::from_value(data.clone())?),
            "agent.started" => Self::AgentStarted(serde_json::from_value(data.clone())?),
            "agent.plan" => Self::AgentPlan(serde_json::from_value(data.clone())?),
            "agent.text.delta" => Self::AgentTextDelta(serde_json::from_value(data.clone())?),
            "agent.text.done" => Self::AgentTextDone(serde_json::from_value(data.clone())?),
            "agent.reasoning.delta" => {
                Self::AgentReasoningDelta(serde_json::from_value(data.clone())?)
            }
            "agent.reasoning.done" => {
                Self::AgentReasoningDone(serde_json::from_value(data.clone())?)
            }
            "agent.delegated" => Self::AgentDelegated(serde_json::from_value(data.clone())?),
            "agent.tool.start" => Self::AgentToolStart(serde_json::from_value(data.clone())?),
            "agent.tool.delta" => Self::AgentToolDelta(serde_json::from_value(data.clone())?),
            "agent.tool.complete" => Self::AgentToolComplete(serde_json::from_value(data.clone())?),
            "agent.tool.request" => Self::AgentToolRequest(serde_json::from_value(data.clone())?),
            "agent.tool.result" => Self::AgentToolResult(serde_json::from_value(data.clone())?),
            "agent.escalate" => Self::AgentEscalate(serde_json::from_value(data.clone())?),
            "agent.escalation.result" => {
                Self::AgentEscalationResult(serde_json::from_value(data.clone())?)
            }
            "agent.artifact" => Self::AgentArtifact(serde_json::from_value(data.clone())?),
            "agent.artifact.mutation" => {
                Self::AgentArtifactMutation(serde_json::from_value(data.clone())?)
            }
            "agent.context.compacting" => {
                Self::AgentContextCompacting(serde_json::from_value(data.clone())?)
            }
            "agent.context.compacted" => {
                Self::AgentContextCompacted(serde_json::from_value(data.clone())?)
            }
            "agent.done" => Self::AgentDone(serde_json::from_value(data.clone())?),
            "agent.failed" => Self::AgentFailed(serde_json::from_value(data.clone())?),
            "approval.request" => Self::ApprovalRequest(serde_json::from_value(data.clone())?),
            "approval.response" => Self::ApprovalResponse(serde_json::from_value(data.clone())?),
            "approval.expire" => Self::ApprovalExpire(serde_json::from_value(data.clone())?),
            "task.started" => Self::TaskStarted(serde_json::from_value(data.clone())?),
            "task.event" => Self::TaskEvent(serde_json::from_value(data.clone())?),
            "task.completed" => Self::TaskCompleted(serde_json::from_value(data.clone())?),
            "task.failed" => Self::TaskFailed(serde_json::from_value(data.clone())?),
            "task.cancelled" => Self::TaskCancelled(serde_json::from_value(data.clone())?),
            "chat.delivery.queued" => {
                Self::ChatDeliveryQueued(serde_json::from_value(data.clone())?)
            }
            "chat.delivery.delivered" => {
                Self::ChatDeliveryDelivered(serde_json::from_value(data.clone())?)
            }
            "chat.cron.wakeup" => Self::ChatCronWakeup(serde_json::from_value(data.clone())?),
            "billing.limit_reached" => {
                Self::BillingLimitReached(serde_json::from_value(data.clone())?)
            }
            "billing.credit_exhausted" => {
                Self::BillingCreditExhausted(serde_json::from_value(data.clone())?)
            }
            _ => Self::Unknown(data.clone()),
        })
    }
}
