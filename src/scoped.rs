use crate::{
    models::CsrfResource, transport::CredentialScope, Client, Error, Operation, Params, Payload,
};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use ring::{
    hmac,
    rand::{SecureRandom, SystemRandom},
};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex};

/// Human web-session transport. Its private cookie jar is never shared with a
/// project, provider callback or internal-service client.
pub struct HumanSessionClient {
    pub(crate) inner: Client,
    pub(crate) lifecycle: tokio::sync::Mutex<()>,
}
impl HumanSessionClient {
    pub fn new(base: &str) -> Result<Self, Error> {
        Ok(Self {
            inner: Client::new_scoped(
                base,
                None,
                None,
                CredentialScope::Human(Arc::new(Mutex::new(None))),
                false,
            )?,
            lifecycle: tokio::sync::Mutex::new(()),
        })
    }
    /// Fetch or refresh the CSRF token in the same cookie jar.
    pub async fn get_auth_csrf(&self, params: Params) -> Result<CsrfResource, Error> {
        let _guard = self.lifecycle.lock().await;
        self.inner.clear_csrf()?;
        let reply: CsrfResource = self
            .inner
            .json(Operation::GetAuthCsrf, params, Payload::None)
            .await?;
        let token = reply
            .data
            .get("csrf_token")
            .and_then(serde_json::Value::as_str)
            .ok_or(Error::Protocol("invalid CSRF response"))?;
        self.inner.set_csrf(token)?;
        Ok(reply)
    }
}

/// Public, credential-free routes and provider callbacks. Signed callbacks
/// accept exact caller-provided bytes and signature parameters.
pub struct PublicCallbackClient {
    pub(crate) inner: Client,
}
impl PublicCallbackClient {
    pub fn new(base: &str) -> Result<Self, Error> {
        Ok(Self {
            inner: Client::new_scoped(base, None, None, CredentialScope::Public, false)?,
        })
    }
}

/// Private internal service bearer: never a project API key or human session.
pub struct InternalServiceClient {
    pub(crate) inner: Client,
}
impl InternalServiceClient {
    pub fn new(base: &str, service_token: &str) -> Result<Self, Error> {
        Self::build(base, service_token, false)
    }
    /// Explicit opt-in only for an operator-trusted private service network.
    /// No environment proxy or redirects are used.
    pub fn new_trusted_private_http(base: &str, service_token: &str) -> Result<Self, Error> {
        Self::build(base, service_token, true)
    }
    fn build(base: &str, token: &str, trusted: bool) -> Result<Self, Error> {
        if token.is_empty() || token.starts_with("envai_sk_") {
            return Err(Error::Config("distinct internal service token required"));
        }
        Ok(Self {
            inner: Client::new_scoped(base, Some(token), None, CredentialScope::Internal, trusted)?,
        })
    }
}

/// Internal billing channel. The deployment secret is independent of every
/// other credential and never transmitted; exact request bytes are HMAC signed.
pub struct BillingServiceClient {
    pub(crate) inner: Client,
}
impl BillingServiceClient {
    pub fn new(base: &str, secret: &[u8]) -> Result<Self, Error> {
        Self::build(base, secret, false)
    }
    /// Explicit opt-in only for an operator-trusted private service network.
    /// No environment proxy or redirects are used.
    pub fn new_trusted_private_http(base: &str, secret: &[u8]) -> Result<Self, Error> {
        Self::build(base, secret, true)
    }
    fn build(base: &str, secret: &[u8], trusted: bool) -> Result<Self, Error> {
        if secret.len() < 32
            || !secret.iter().all(u8::is_ascii)
            || secret.iter().all(u8::is_ascii_whitespace)
            || secret.starts_with(b"envai_sk_")
        {
            return Err(Error::Config("distinct billing service secret required"));
        }
        Ok(Self {
            inner: Client::new_scoped(
                base,
                None,
                None,
                CredentialScope::Billing(Arc::from(secret)),
                trusted,
            )?,
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| {
            [
                HEX[(byte >> 4) as usize] as char,
                HEX[(byte & 15) as usize] as char,
            ]
        })
        .collect()
}

pub(crate) fn billing_headers(
    secret: &[u8],
    method: &str,
    path: &str,
    bytes: &[u8],
    headers: &mut HeaderMap,
) -> Result<(), Error> {
    if !path.starts_with("/internal/v1/billing/")
        || path.starts_with("//")
        || path.contains(['?', '#', '@'])
    {
        return Err(Error::Config("invalid billing service path"));
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| Error::Config("invalid service clock"))?
        .as_secs()
        .to_string();
    let mut nonce = [0u8; 16];
    SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| Error::Protocol("secure nonce unavailable"))?;
    let nonce = hex(&nonce);
    let digest = hex(&Sha256::digest(bytes));
    let signed = format!("envai-billing\n{timestamp}\n{nonce}\n{method}\n{path}\n{digest}");
    let signature = hex(hmac::sign(
        &hmac::Key::new(hmac::HMAC_SHA256, secret),
        signed.as_bytes(),
    )
    .as_ref());
    for (name, value) in [
        ("x-envai-billing-audience", "envai-billing"),
        ("x-envai-billing-timestamp", timestamp.as_str()),
        ("x-envai-billing-nonce", nonce.as_str()),
        ("x-envai-billing-signature", signature.as_str()),
    ] {
        let mut value =
            HeaderValue::from_str(value).map_err(|_| Error::Protocol("invalid billing proof"))?;
        value.set_sensitive(true);
        headers.insert(HeaderName::from_static(name), value);
    }
    Ok(())
}

pub(crate) fn explicit_null_payload(
    body: impl serde::Serialize,
    nulls: impl Iterator<Item = &'static str>,
) -> Result<Payload, Error> {
    let mut value = serde_json::to_value(body)?;
    let fields = value
        .as_object_mut()
        .ok_or(Error::Protocol("invalid nullable request object"))?;
    let mut seen = std::collections::BTreeSet::new();
    for field in nulls {
        if !seen.insert(field) || fields.contains_key(field) {
            return Err(Error::Parameter(field.into()));
        }
        fields.insert(field.into(), serde_json::Value::Null);
    }
    Ok(Payload::Json(value))
}
