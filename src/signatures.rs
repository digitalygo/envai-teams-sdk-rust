use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use ring::signature::{UnparsedPublicKey, ED25519};
use serde::Deserialize;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::{Client, Error, Operation, Params, Payload};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum SignatureError {
    #[error("invalid signed message: {0}")]
    Invalid(&'static str),
    #[error("signing keys could not be loaded")]
    Keys(#[source] Error),
    #[error("signature verification failed")]
    Verification,
}

#[derive(Clone, Deserialize)]
struct Jwk {
    kty: String,
    crv: String,
    x: String,
    kid: String,
    #[serde(rename = "use")]
    use_: String,
    #[serde(default)]
    alg: String,
}

#[derive(Deserialize)]
struct KeySet {
    keys: Vec<Jwk>,
}

struct CachedKeys {
    expires: Instant,
    keys: HashMap<String, Jwk>,
}

pub(crate) struct KeyCache {
    client: Client,
    operation: Operation,
    ttl: Duration,
    entries: Mutex<Option<CachedKeys>>,
}

impl KeyCache {
    pub(crate) fn new(client: Client, operation: Operation, ttl: Duration) -> Self {
        Self {
            client,
            operation,
            ttl: if ttl.is_zero() {
                Duration::from_secs(300)
            } else {
                ttl
            },
            entries: Mutex::new(None),
        }
    }

    async fn lookup(&self, kid: &str) -> Result<Jwk, SignatureError> {
        let mut entries = self.entries.lock().await;
        if let Some(key) = entries.as_ref().and_then(|current| {
            (Instant::now() < current.expires)
                .then(|| current.keys.get(kid))
                .flatten()
        }) {
            return Ok(key.clone());
        }
        let source: KeySet = self
            .client
            .json(self.operation, Params::default(), Payload::None)
            .await
            .map_err(SignatureError::Keys)?;
        let mut keys = HashMap::with_capacity(source.keys.len());
        for key in source.keys {
            if keys.insert(key.kid.clone(), key).is_some() {
                return Err(SignatureError::Invalid("duplicate signing key identifier"));
            }
        }
        let key = keys.get(kid).cloned();
        let now = Instant::now();
        *entries = Some(CachedKeys {
            expires: now.checked_add(self.ttl).unwrap_or(now),
            keys,
        });
        key.ok_or(SignatureError::Invalid("unknown signing key"))
    }

    pub(crate) async fn verify(
        &self,
        kid: &str,
        signature: &str,
        input: &[u8],
        explicit_alg: bool,
    ) -> Result<(), SignatureError> {
        let signature = decode::<64>(signature)?;
        let key = self.lookup(kid).await?;
        if key.kty != "OKP"
            || key.crv != "Ed25519"
            || key.use_ != "sig"
            || (key.alg != "EdDSA" && (explicit_alg || !key.alg.is_empty()))
        {
            return Err(SignatureError::Invalid("unexpected signing key type"));
        }
        let public = decode::<32>(&key.x)?;
        UnparsedPublicKey::new(&ED25519, public)
            .verify(input, &signature)
            .map_err(|_| SignatureError::Verification)
    }
}

fn decode<const N: usize>(encoded: &str) -> Result<[u8; N], SignatureError> {
    let bad = SignatureError::Invalid("malformed signature or key encoding");
    if encoded.len() != (4 * N).div_ceil(3) {
        return Err(bad);
    }
    let raw = URL_SAFE_NO_PAD.decode(encoded).map_err(|_| bad)?;
    let result: [u8; N] = raw
        .try_into()
        .map_err(|_| SignatureError::Invalid("incorrect signature or key length"))?;
    if URL_SAFE_NO_PAD.encode(result) != encoded {
        return Err(SignatureError::Invalid(
            "noncanonical signature or key encoding",
        ));
    }
    Ok(result)
}

#[derive(Clone, Deserialize)]
pub struct ScopedToolSignature {
    pub version: u8,
    pub kid: String,
    pub sig: String,
}

#[derive(Clone, Deserialize)]
pub struct ToolSignature {
    pub alg: String,
    pub kid: String,
    pub sig: String,
    pub scoped: Option<ScopedToolSignature>,
}

#[derive(Clone, Deserialize)]
pub struct ToolRequest {
    pub call_id: String,
    pub tool_name: String,
    pub kind: String,
    pub args: Value,
    pub signature: ToolSignature,
}

pub struct ToolVerifier {
    keys: KeyCache,
}

impl ToolVerifier {
    pub fn new(client: Client, ttl: Duration) -> Self {
        Self {
            keys: KeyCache::new(client, Operation::GetJwks, ttl),
        }
    }

    pub async fn verify_legacy(&self, request: &ToolRequest) -> Result<(), SignatureError> {
        if request.signature.alg != "EdDSA" || !single_line(&request.signature.kid) {
            return Err(SignatureError::Invalid("client tool signature metadata"));
        }
        self.keys
            .verify(
                &request.signature.kid,
                &request.signature.sig,
                &tool_input(request, None)?,
                false,
            )
            .await
    }

    /// Verify the original foreground event against persisted chat and turn IDs.
    /// This path never falls back to the legacy signature.
    pub async fn verify_scoped(
        &self,
        envelope: &Value,
        chat_id: &str,
        turn_id: &str,
    ) -> Result<ToolRequest, SignatureError> {
        let request = scoped_request(envelope, chat_id, turn_id)?;
        let proof = request
            .signature
            .scoped
            .as_ref()
            .filter(|proof| proof.version == 1 && single_line(&proof.kid))
            .ok_or(SignatureError::Invalid(
                "missing or invalid scoped signature",
            ))?;
        let bytes = tool_input(&request, Some((chat_id, turn_id)))?;
        self.keys
            .verify(&proof.kid, &proof.sig, &bytes, false)
            .await?;
        Ok(request)
    }
}

fn scoped_request(
    envelope: &Value,
    chat_id: &str,
    turn_id: &str,
) -> Result<ToolRequest, SignatureError> {
    if envelope.get("v").and_then(Value::as_u64) != Some(3)
        || envelope.get("type").and_then(Value::as_str) != Some("agent.tool.request")
        || envelope.get("chat_id").and_then(Value::as_str) != Some(chat_id)
        || envelope.get("turn_id").and_then(Value::as_str) != Some(turn_id)
        || envelope.get("task_id").is_some_and(|v| !v.is_null())
        || !single_line(chat_id)
        || !single_line(turn_id)
    {
        return Err(SignatureError::Invalid(
            "tool request not in the expected foreground turn",
        ));
    }
    serde_json::from_value(envelope.get("data").cloned().unwrap_or(Value::Null))
        .map_err(|_| SignatureError::Invalid("invalid tool request"))
}

fn single_line(text: &str) -> bool {
    !text.is_empty() && !text.bytes().any(|b| b.is_ascii_control())
}

fn tool_input(
    request: &ToolRequest,
    scope: Option<(&str, &str)>,
) -> Result<Vec<u8>, SignatureError> {
    if request.kind != "client"
        || !request.args.is_object()
        || !single_line(&request.call_id)
        || !single_line(&request.tool_name)
    {
        return Err(SignatureError::Invalid("invalid client tool request"));
    }
    let mut buffer = match scope {
        Some((chat_id, turn_id)) => {
            format!("envai-teams:client-tool:scope:v1\n{chat_id}\n{turn_id}\n").into_bytes()
        }
        None => Vec::new(),
    };
    buffer.extend_from_slice(format!("{}\n{}\n", request.call_id, request.tool_name).as_bytes());
    buffer.extend(
        serde_json_canonicalizer::to_vec(&request.args)
            .map_err(|_| SignatureError::Invalid("noncanonical tool arguments"))?,
    );
    Ok(buffer)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn scoped_tool_input_matches_canonical_wire_shape() {
        let event = json!({
            "v":3,"type":"agent.tool.request","chat_id":"chat","turn_id":"turn",
            "data":{"kind":"client","call_id":"call","tool_name":"lookup",
                "args":{"z":1.0,"a":"test"},"signature":{"alg":"EdDSA","kid":"k","sig":"legacy",
                "scoped":{"version":1,"kid":"k","sig":"scoped"}}}
        });
        let request = scoped_request(&event, "chat", "turn").unwrap();
        assert_eq!(
            tool_input(&request, Some(("chat", "turn"))).unwrap(),
            b"envai-teams:client-tool:scope:v1\nchat\nturn\ncall\nlookup\n{\"a\":\"test\",\"z\":1}"
        );
        assert!(scoped_request(&event, "other", "turn").is_err());
    }
}
