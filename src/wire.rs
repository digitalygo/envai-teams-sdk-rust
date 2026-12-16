use crate::Error;
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::OnceLock;

const V3: &str = include_str!("../contracts/events.json");
const V2: &str = include_str!("../contracts/events-v2.json");
static V3_EVENT: OnceLock<Option<jsonschema::Validator>> = OnceLock::new();
static V2_EVENT: OnceLock<Option<jsonschema::Validator>> = OnceLock::new();

fn event_validator(schema: &str) -> Option<jsonschema::Validator> {
    let source: Value = serde_json::from_str(schema).ok()?;
    let root = json!({
        "$schema": source.get("$schema")?,
        "$defs": source.get("$defs")?,
        "$ref": "#/$defs/Event"
    });
    jsonschema::options()
        .should_validate_formats(true)
        .build(&root)
        .ok()
}

#[derive(Clone, Debug, Deserialize)]
pub struct WireEvent {
    pub v: u8,
    pub id: String,
    pub seq: i64,
    pub ts: String,
    pub chat_id: String,
    pub turn_id: Option<String>,
    pub agent: Option<Value>,
    #[serde(rename = "type")]
    pub kind: String,
    pub data: Value,
}

impl WireEvent {
    pub fn decode(value: &Value) -> Result<Self, Error> {
        let validator = match value.get("v").and_then(Value::as_u64) {
            Some(3) => V3_EVENT.get_or_init(|| event_validator(V3)),
            Some(2) => V2_EVENT.get_or_init(|| event_validator(V2)),
            _ => return Err(Error::Protocol("unsupported event version")),
        }
        .as_ref()
        .ok_or(Error::Protocol("cannot initialize event schema"))?;

        if !validator.is_valid(value) {
            return Err(Error::Protocol("event does not match the protocol schema"));
        }
        let event: Self = serde_json::from_value(value.clone())?;
        let privacy = matches!(
            event.kind.as_str(),
            "turn.anonymization.started" | "turn.anonymization.finished" | "turn.dictionary.delta"
        ) || event.is_terminal()
            && event.data.get("anonymize") == Some(&Value::Bool(true));
        if privacy
            && (event.v != 3
                || event.turn_id.is_none()
                || event.turn_id.as_deref() != event.data.get("turn_id").and_then(Value::as_str))
        {
            return Err(Error::Protocol("privacy event does not match its envelope"));
        }
        Ok(event)
    }

    pub fn typed_payload(&self) -> Result<crate::event_models::TypedPayload, Error> {
        crate::event_models::TypedPayload::decode(&self.kind, &self.data).map_err(Error::from)
    }

    pub fn is_terminal(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "turn.completed" | "turn.cancelled" | "turn.failed"
        )
    }

    pub fn task_event(&self) -> Option<TaskEvent<'_>> {
        if self.kind != "task.event" {
            return None;
        }
        Some(TaskEvent {
            task_id: self.data.get("task_id")?.as_str()?,
            origin_turn_id: self.data.get("origin_turn_id")?.as_str()?,
            inner_kind: self.data.get("event_type")?.as_str()?,
            inner_data: self.data.get("event_payload")?,
        })
    }
}

pub struct TaskEvent<'a> {
    pub task_id: &'a str,
    pub origin_turn_id: &'a str,
    pub inner_kind: &'a str,
    pub inner_data: &'a Value,
}

impl TaskEvent<'_> {
    pub fn typed_inner_payload(&self) -> Result<crate::event_models::TypedPayload, Error> {
        crate::event_models::TypedPayload::decode(self.inner_kind, self.inner_data)
            .map_err(Error::from)
    }
}
