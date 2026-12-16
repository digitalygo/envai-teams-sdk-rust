use std::{
    fmt::Write,
    sync::OnceLock,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::header::HeaderMap;
use ring::digest::{digest, SHA256};
use serde::Deserialize;
use serde_json::Value;

use crate::{
    models::{BillingState, PhaseResult, WikiFileDeletedEvent, WikiFileProcessedEvent},
    signatures::{KeyCache, SignatureError},
    Client, Operation,
};

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WikiOperationPhases {
    pub inbox: Option<PhaseResult>,
    pub outbox: Option<PhaseResult>,
}

#[derive(Clone, Deserialize)]
pub struct WikiOperationWebhook {
    pub event_id: String,
    pub event_type: String,
    pub operation_id: String,
    pub workspace_id: String,
    pub occurred_at: String,
    pub status: String,
    pub phases: WikiOperationPhases,
    pub finished_at: String,
    pub billing: BillingState,
    pub usage_cost: Value,
}

#[derive(Clone)]
#[non_exhaustive]
pub enum WikiWebhookEvent {
    FileProcessed(WikiFileProcessedEvent),
    FileDeleted(WikiFileDeletedEvent),
    Operation(WikiOperationWebhook),
}

pub struct VerifiedWikiWebhook {
    pub event: WikiWebhookEvent,
    pub raw: Vec<u8>,
}

pub struct WikiWebhookVerifier {
    keys: KeyCache,
    workspace_id: String,
    tolerance: Duration,
    max_body_bytes: usize,
}

impl WikiWebhookVerifier {
    pub fn new(client: Client, workspace_id: impl Into<String>) -> Self {
        Self {
            keys: KeyCache::new(
                client,
                Operation::GetWikiWebhookJwks,
                Duration::from_secs(300),
            ),
            workspace_id: workspace_id.into(),
            tolerance: Duration::from_secs(300),
            max_body_bytes: 1 << 20,
        }
    }

    pub fn with_limits(mut self, tolerance: Duration, max_body_bytes: usize) -> Self {
        if !tolerance.is_zero() {
            self.tolerance = tolerance;
        }
        if max_body_bytes > 0 {
            self.max_body_bytes = max_body_bytes;
        }
        self
    }

    /// Check the exact POST bytes, replay window and intended workspace.
    /// The caller still needs to deduplicate delivery by the verified event id.
    pub async fn verify(
        &self,
        method: &str,
        headers: &HeaderMap,
        body: &[u8],
    ) -> Result<VerifiedWikiWebhook, SignatureError> {
        self.verify_at(method, headers, body, SystemTime::now())
            .await
    }

    pub async fn verify_at(
        &self,
        method: &str,
        headers: &HeaderMap,
        body: &[u8],
        now: SystemTime,
    ) -> Result<VerifiedWikiWebhook, SignatureError> {
        if method != "POST" || body.len() > self.max_body_bytes || self.workspace_id.is_empty() {
            return Err(SignatureError::Invalid(
                "invalid webhook request or configuration",
            ));
        }
        let id = single_header(headers, "envai-webhook-id")?;
        let key = single_header(headers, "envai-webhook-key-id")?;
        let timestamp = single_header(headers, "envai-webhook-timestamp")?;
        let signature = single_header(headers, "envai-webhook-signature")?;
        if !valid_id(id) || !valid_id(key) || !time_is_fresh(timestamp, now, self.tolerance) {
            return Err(SignatureError::Invalid(
                "invalid webhook identity or timestamp",
            ));
        }
        self.keys
            .verify(
                key,
                signature,
                &wiki_signing_input(key, id, timestamp, body),
                true,
            )
            .await?;
        let (body_id, workspace, event) = decode_event(body)?;
        if id != body_id || workspace != self.workspace_id {
            return Err(SignatureError::Invalid(
                "webhook identity or workspace mismatch",
            ));
        }
        Ok(VerifiedWikiWebhook {
            event,
            raw: body.to_vec(),
        })
    }
}

pub fn wiki_signing_input(key: &str, id: &str, timestamp: &str, body: &[u8]) -> Vec<u8> {
    let mut buffer = format!("envai-webhook-v1\n{key}\n{id}\n{timestamp}\n");
    for byte in digest(&SHA256, body).as_ref() {
        let _ = write!(buffer, "{byte:02x}");
    }
    buffer.into_bytes()
}

fn single_header<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str, SignatureError> {
    let entries = headers.get_all(name);
    let mut values = entries.iter();
    let value = values
        .next()
        .and_then(|v| v.to_str().ok())
        .filter(|v| !v.is_empty());
    match (value, values.next()) {
        (Some(value), None) => Ok(value),
        _ => Err(SignatureError::Invalid(
            "missing or duplicate signing header",
        )),
    }
}

fn valid_id(id: &str) -> bool {
    (1..=255).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

fn time_is_fresh(timestamp: &str, now: SystemTime, tolerance: Duration) -> bool {
    if !(1..=11).contains(&timestamp.len())
        || timestamp.starts_with('0')
        || !timestamp.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let Ok(timestamp) = timestamp.parse::<u64>() else {
        return false;
    };
    now.duration_since(UNIX_EPOCH)
        .is_ok_and(|seconds| seconds.as_secs().abs_diff(timestamp) <= tolerance.as_secs())
}

fn valid_event_schema(data: &Value) -> bool {
    static VALIDATOR: OnceLock<Option<jsonschema::Validator>> = OnceLock::new();
    VALIDATOR
        .get_or_init(|| {
            let mut schema: Value =
                serde_json::from_str(include_str!("../contracts/wiki.json")).ok()?;
            schema.as_object_mut()?.insert(
                "$ref".into(),
                Value::String("#/$defs/WikiWebhookEvent".into()),
            );
            jsonschema::options()
                .should_validate_formats(true)
                .build(&schema)
                .ok()
        })
        .as_ref()
        .is_some_and(|validator| validator.is_valid(data))
}

fn decode_event(body: &[u8]) -> Result<(String, String, WikiWebhookEvent), SignatureError> {
    let data: Value = serde_json::from_slice(body)
        .map_err(|_| SignatureError::Invalid("invalid webhook JSON"))?;
    if !valid_event_schema(&data) {
        return Err(SignatureError::Invalid("invalid Wiki event schema"));
    }
    let field = |key| {
        data.get(key)
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
    };
    let event_id = field("event_id").ok_or(SignatureError::Invalid("missing event id"))?;
    let workspace_id =
        field("workspace_id").ok_or(SignatureError::Invalid("missing workspace id"))?;
    let event_type = field("event_type").ok_or(SignatureError::Invalid("missing event type"))?;
    if field("schema_version") != Some("1")
        || field("operation_id").is_none()
        || field("occurred_at").is_none()
    {
        return Err(SignatureError::Invalid("invalid Wiki event envelope"));
    }
    let invalid = |_| SignatureError::Invalid("invalid Wiki event payload");
    let own = (event_id.to_owned(), workspace_id.to_owned());
    let event = match event_type {
        "wiki.inbox.file.processed" if field("availability") == Some("raw") => {
            let event: WikiFileProcessedEvent = serde_json::from_value(data).map_err(invalid)?;
            if event.source_revision < 1 {
                return Err(SignatureError::Invalid("invalid file revision"));
            }
            WikiWebhookEvent::FileProcessed(event)
        }
        "wiki.outbox.file.deleted"
            if field("lifecycle") == Some("deleted")
                && data.get("previous_canonical_raw_path").is_some() =>
        {
            let event: WikiFileDeletedEvent = serde_json::from_value(data).map_err(invalid)?;
            if event.source_revision < 1 {
                return Err(SignatureError::Invalid("invalid file revision"));
            }
            WikiWebhookEvent::FileDeleted(event)
        }
        "wiki.inbox.completed"
        | "wiki.outbox.completed"
        | "wiki.sync.completed"
        | "wiki.inbox.failed"
        | "wiki.outbox.failed"
        | "wiki.sync.failed" => {
            let expected = event_type.rsplit_once('.').map(|(_, suffix)| suffix);
            if field("status") != expected || field("finished_at").is_none() {
                return Err(SignatureError::Invalid("operation event status mismatch"));
            }
            WikiWebhookEvent::Operation(serde_json::from_value(data).map_err(invalid)?)
        }
        _ => return Err(SignatureError::Invalid("unsupported Wiki webhook event")),
    };
    Ok((own.0, own.1, event))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn signs_exact_raw_bytes() {
        assert_eq!(
            wiki_signing_input("key", "event", "123", b"{}"),
            b"envai-webhook-v1\nkey\nevent\n123\n44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
        );
        assert_ne!(
            wiki_signing_input("key", "event", "123", b"{}"),
            wiki_signing_input("key", "event", "123", b"{}\n")
        );
    }

    #[test]
    fn rejects_duplicate_headers_and_out_of_window_timestamp() {
        let mut headers = HeaderMap::new();
        headers.append("envai-webhook-id", "id".parse().unwrap());
        headers.append("envai-webhook-id", "id".parse().unwrap());
        assert!(single_header(&headers, "envai-webhook-id").is_err());
        let now = UNIX_EPOCH + Duration::from_secs(1000);
        assert!(time_is_fresh("701", now, Duration::from_secs(300)));
        assert!(!time_is_fresh("699", now, Duration::from_secs(300)));
        assert!(!time_is_fresh("1301", now, Duration::from_secs(300)));
    }

    #[test]
    fn decodes_only_supported_file_states() {
        let mut event = json!({
            "schema_version":"1","event_id":"id","workspace_id":"workspace","operation_id":"op",
            "event_type":"wiki.inbox.file.processed","occurred_at":"2026-12-16T00:00:00Z",
            "file_id":"file","source_revision":1,"canonical_raw_path":"raw/file","availability":"raw"
        });
        let result = decode_event(event.to_string().as_bytes()).unwrap();
        assert_eq!((result.0.as_str(), result.1.as_str()), ("id", "workspace"));
        assert!(matches!(result.2, WikiWebhookEvent::FileProcessed(_)));
        event["availability"] = json!("inbox");
        assert!(decode_event(event.to_string().as_bytes()).is_err());
    }
}
