use crate::Operation;
use futures_core::Stream;
use futures_util::StreamExt;
use reqwest::{header, multipart, Method, Response};
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};
use url::Url;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("invalid configuration: {0}")]
    Config(&'static str),
    #[error("invalid operation parameter: {0}")]
    Parameter(String),
    #[error("wrong request body or response type for {0}")]
    Body(&'static str),
    #[error("operation unavailable with current credentials: {0}")]
    Unsupported(&'static str),
    #[error("HTTP transport failed")]
    Transport(#[source] reqwest::Error),
    #[error("HTTP {status}: {code}")]
    Api {
        status: u16,
        code: String,
        error_type: Option<String>,
        request_id: Option<String>,
    },
    #[error("invalid JSON response")]
    Json(#[from] serde_json::Error),
    #[error("privacy validation failed: {0}")]
    Privacy(&'static str),
    #[error("response exceeds configured size limit")]
    ResponseTooLarge,
    #[error("protocol error: {0}")]
    Protocol(&'static str),
    #[error("invalid event stream")]
    EventStream,
}

impl From<reqwest::Error> for Error {
    fn from(value: reqwest::Error) -> Self {
        Self::Transport(value.without_url())
    }
}

#[derive(Default)]
pub struct Params {
    pub path: BTreeMap<String, String>,
    pub query: BTreeMap<String, Vec<String>>,
    pub headers: BTreeMap<String, String>,
}

pub enum Payload {
    None,
    Json(Value),
    Multipart(multipart::Form),
    /// Exact provider callback bytes; accepted only by explicitly scoped callback operations.
    Raw(Vec<u8>, &'static str),
}

impl Payload {
    pub fn json(value: impl serde::Serialize) -> Result<Self, Error> {
        Ok(Self::Json(serde_json::to_value(value)?))
    }
}

#[derive(Debug)]
pub struct Event {
    pub id: String,
    pub kind: String,
    pub data: Value,
}
pub type EventStream = Pin<Box<dyn Stream<Item = Result<Event, Error>> + Send>>;

#[derive(Clone, Copy, Debug)]
pub struct RetryPolicy {
    pub retries: u8,
    pub base_delay: Duration,
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            retries: 0,
            base_delay: Duration::from_millis(250),
            max_delay: Duration::from_secs(30),
        }
    }
}

impl RetryPolicy {
    fn delay(self, attempt: u8, header: Option<&header::HeaderValue>) -> Duration {
        let exponential = self.base_delay.saturating_mul(1_u32 << attempt);
        let advised = header
            .and_then(|v| v.to_str().ok())
            .and_then(|value| {
                value
                    .parse::<u64>()
                    .map(Duration::from_secs)
                    .ok()
                    .or_else(|| {
                        chrono::DateTime::parse_from_rfc2822(value)
                            .ok()
                            .map(|date| {
                                (date.with_timezone(&chrono::Utc) - chrono::Utc::now())
                                    .to_std()
                                    .unwrap_or_default()
                            })
                    })
            })
            .unwrap_or_default();
        exponential.max(advised).min(self.max_delay)
    }
}

#[derive(Clone)]
pub(crate) enum CredentialScope {
    Project,
    Human(Arc<Mutex<Option<header::HeaderValue>>>),
    Public,
    Internal,
    Billing(Arc<[u8]>),
}

#[derive(Clone)]
pub struct Client {
    base: Url,
    token: Option<header::HeaderValue>,
    project: Option<header::HeaderValue>,
    http: reqwest::Client,
    public_http: reqwest::Client,
    scope: CredentialScope,
    retry: RetryPolicy,
}

impl Client {
    pub fn new(base: &str, api_key: Option<&str>, project: Option<&str>) -> Result<Self, Error> {
        Self::new_scoped(base, api_key, project, CredentialScope::Project, false)
    }

    pub(crate) fn new_scoped(
        base: &str,
        api_key: Option<&str>,
        project: Option<&str>,
        scope: CredentialScope,
        trusted_private_http: bool,
    ) -> Result<Self, Error> {
        let mut base = Url::parse(base).map_err(|_| Error::Config("invalid base URL"))?;
        let is_loopback = matches!(
            base.host_str(),
            Some("localhost" | "127.0.0.1" | "[::1]" | "::1")
        );
        let private_scope = matches!(
            scope,
            CredentialScope::Internal | CredentialScope::Billing(_)
        );
        if trusted_private_http && !private_scope {
            return Err(Error::Config(
                "private HTTP requires an internal service credential",
            ));
        }
        if (base.scheme() != "https"
            && !(base.scheme() == "http" && (is_loopback || trusted_private_http)))
            || base.host_str().is_none()
            || !base.username().is_empty()
            || base.password().is_some()
            || base.query().is_some()
            || base.fragment().is_some()
        {
            return Err(Error::Config(
                "use an HTTPS API base URL or HTTP on loopback",
            ));
        }
        if private_scope && !matches!(base.path().trim_end_matches('/'), "" | "/api/v1") {
            return Err(Error::Config("internal base must be an origin or /api/v1"));
        }
        if base.path() == "/" {
            base.set_path("/api/v1");
        } else if !base.path().trim_end_matches('/').ends_with("/api/v1") {
            return Err(Error::Config("API base path must end in /api/v1"));
        }
        let token = api_key
            .map(|key| {
                if key.is_empty() || key.bytes().any(|byte| !byte.is_ascii_graphic()) {
                    return Err(Error::Config("invalid API key"));
                }
                let mut value = header::HeaderValue::from_str(&format!("Bearer {key}"))
                    .map_err(|_| Error::Config("invalid API key"))?;
                value.set_sensitive(true);
                Ok(value)
            })
            .transpose()?;
        let project = project
            .map(|value| {
                header::HeaderValue::from_str(value)
                    .map_err(|_| Error::Config("invalid project ID"))
            })
            .transpose()?;
        let builder = || {
            reqwest::Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
        };
        let public_http = if private_scope {
            builder().no_proxy().build()?
        } else {
            builder().build()?
        };
        let http = if matches!(scope, CredentialScope::Human(_)) {
            builder().cookie_store(true).build()?
        } else {
            public_http.clone()
        };
        Ok(Self {
            base,
            token,
            project,
            http,
            public_http,
            scope,
            retry: RetryPolicy::default(),
        })
    }

    /// Optional retries for JSON GETs returning 429, 502, 503 or 504. Mutations
    /// and event streams are never replayed by this policy.
    pub fn with_read_retries(mut self, policy: RetryPolicy) -> Result<Self, Error> {
        if policy.retries > 10
            || policy.base_delay.is_zero()
            || policy.max_delay < policy.base_delay
            || policy.max_delay > Duration::from_secs(60)
        {
            return Err(Error::Config("invalid read retry budget"));
        }
        self.retry = policy;
        Ok(self)
    }

    pub(crate) fn set_csrf(&self, token: &str) -> Result<(), Error> {
        let CredentialScope::Human(csrf) = &self.scope else {
            return Err(Error::Config("human session required"));
        };
        if token.is_empty() || token.bytes().any(|b| !b.is_ascii_graphic()) {
            return Err(Error::Protocol("invalid CSRF token"));
        }
        let mut token = header::HeaderValue::from_str(token)
            .map_err(|_| Error::Protocol("invalid CSRF token"))?;
        token.set_sensitive(true);
        *csrf
            .lock()
            .map_err(|_| Error::Protocol("session state unavailable"))? = Some(token);
        Ok(())
    }

    pub(crate) fn clear_csrf(&self) -> Result<(), Error> {
        let CredentialScope::Human(csrf) = &self.scope else {
            return Err(Error::Config("human session required"));
        };
        *csrf
            .lock()
            .map_err(|_| Error::Protocol("session state unavailable"))? = None;
        Ok(())
    }

    fn ensure_scope(&self, op: Operation) -> Result<(), Error> {
        let spec = op.spec();
        let allowed = match &self.scope {
            CredentialScope::Project => {
                spec.project_inventory && (spec.project_auth || spec.public)
            }
            CredentialScope::Human(_) => {
                (spec.human || spec.guest)
                    && !matches!(
                        op,
                        Operation::CreateImageGeneration | Operation::UploadImage
                    )
            }
            CredentialScope::Public => spec.public,
            CredentialScope::Internal => spec.internal,
            CredentialScope::Billing(_) => spec.billing,
        };
        if allowed {
            Ok(())
        } else {
            Err(Error::Unsupported(spec.id))
        }
    }

    async fn dispatch(
        &self,
        op: Operation,
        params: Params,
        payload: Payload,
    ) -> Result<Response, Error> {
        let spec = op.spec();
        self.ensure_scope(op)?;
        let scoped = !matches!(self.scope, CredentialScope::Project);
        let mut url = self.base.clone();
        if spec.billing || matches!(op, Operation::GetJwks | Operation::GetWikiWebhookJwks) {
            url.set_path("/");
        }
        {
            let mut parts = url
                .path_segments_mut()
                .map_err(|_| Error::Config("invalid base path"))?;
            parts.pop_if_empty();
            for part in spec.path.trim_start_matches('/').split('/') {
                if let Some(key) = part.strip_prefix('{').and_then(|x| x.strip_suffix('}')) {
                    let value = params
                        .path
                        .get(key)
                        .filter(|s| !s.is_empty() && *s != "." && *s != "..")
                        .ok_or_else(|| Error::Parameter(key.into()))?;
                    parts.push(value);
                } else {
                    parts.push(part);
                }
            }
        }
        let sensitive = matches!(
            op,
            Operation::RecoverChatDictionary | Operation::RecoverProtectedContext
        ) || matches!(&payload, Payload::Json(data) if op == Operation::SendChatMessage
                && data.get("anonymize") == Some(&Value::Bool(true)));
        let mut headers = header::HeaderMap::new();
        if matches!(self.scope, CredentialScope::Project) && spec.authenticated || spec.internal {
            headers.insert(
                header::AUTHORIZATION,
                self.token
                    .clone()
                    .ok_or(Error::Config("credential required"))?,
            );
            if let Some(project) = &self.project {
                headers.insert(
                    header::HeaderName::from_static("x-envai-project-id"),
                    project.clone(),
                );
            }
        }
        if let CredentialScope::Human(csrf) = &self.scope {
            if (spec.human || spec.guest) && !matches!(spec.method, "GET" | "HEAD" | "OPTIONS") {
                let mut state = csrf
                    .lock()
                    .map_err(|_| Error::Protocol("session state unavailable"))?;
                let token = state
                    .clone()
                    .ok_or(Error::Config("fetch CSRF token before a human mutation"))?;
                headers.insert(header::HeaderName::from_static("x-csrf-token"), token);
                if matches!(
                    op,
                    Operation::Login
                        | Operation::RegisterUser
                        | Operation::RegisterFromInvitation
                        | Operation::Logout
                        | Operation::ResetPassword
                ) {
                    // Auth state can rotate even when the response is lost.
                    *state = None;
                }
            }
        }
        let billing_body = if let CredentialScope::Billing(secret) = &self.scope {
            let Payload::Json(data) = &payload else {
                return Err(Error::Body(spec.id));
            };
            if !params.query.is_empty() || url.query().is_some() {
                return Err(Error::Parameter("billing query".into()));
            }
            crate::contract::validate_scoped_schema(op, None, data)?;
            let bytes = serde_json::to_vec(data)?;
            if bytes.len() > 131072 {
                return Err(Error::ResponseTooLarge);
            }
            crate::scoped::billing_headers(secret, spec.method, url.path(), &bytes, &mut headers)?;
            Some(bytes)
        } else {
            None
        };
        if scoped {
            // Scoped credentials and signatures can only originate in their own transport.
            let mut seen = std::collections::BTreeSet::new();
            for name in params.headers.keys() {
                let key = name.to_ascii_lowercase();
                if !seen.insert(key.clone())
                    || matches!(key.as_str(), "authorization" | "cookie" | "x-csrf-token")
                    || key.starts_with("x-envai-billing-")
                    || !spec
                        .parameters
                        .iter()
                        .any(|p| p.location == "header" && p.name.eq_ignore_ascii_case(name))
                        && !(key == "x-envai-contract-version"
                            && spec.path.contains("/completions")
                            && params.headers.get(name).is_some_and(|v| v == "3"))
                {
                    return Err(Error::Parameter(name.clone()));
                }
            }
            if params.query.keys().any(|name| {
                !spec
                    .parameters
                    .iter()
                    .any(|p| p.location == "query" && p.name == name)
            }) || params
                .path
                .keys()
                .any(|name| !spec.path.contains(&format!("{{{name}}}")))
            {
                return Err(Error::Parameter("unknown scoped operation selector".into()));
            }
        }
        for param in spec.parameters {
            match param.location {
                "header" => {
                    let name = header::HeaderName::from_bytes(param.name.as_bytes())
                        .map_err(|_| Error::Parameter(param.name.into()))?;
                    if let Some(value) = params
                        .headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(param.name))
                        .map(|(_, v)| v)
                    {
                        headers.insert(
                            name,
                            header::HeaderValue::from_str(value)
                                .map_err(|_| Error::Parameter(param.name.into()))?,
                        );
                    } else if param.required && !headers.contains_key(&name) {
                        return Err(Error::Parameter(param.name.into()));
                    }
                }
                "query" => match params.query.get(param.name) {
                    Some(values) if !values.is_empty() && (param.repeated || values.len() == 1) => {
                        for value in values {
                            url.query_pairs_mut().append_pair(param.name, value);
                        }
                    }
                    None if !param.required => {}
                    _ => return Err(Error::Parameter(param.name.into())),
                },
                _ => {}
            }
        }
        let legacy = matches!(
            op,
            Operation::GetCapabilitiesLegacy | Operation::StreamChatEventsLegacy
        );
        if legacy {
            headers.insert(
                header::HeaderName::from_static("x-envai-contract-version"),
                header::HeaderValue::from_static("2"),
            );
        }
        if spec.path.starts_with("/atp/v3/")
            || spec.path.contains("/attachments")
            || spec.path.contains("/completions")
            || spec.authenticated
                && (spec.path.contains("/wiki/") || spec.path.contains("/files/sources"))
        {
            headers.insert(
                header::HeaderName::from_static("x-envai-contract-version"),
                header::HeaderValue::from_static("3"),
            );
            if let Some(value) = params
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("x-envai-extensions"))
                .map(|(_, v)| v)
            {
                headers.insert(
                    header::HeaderName::from_static("x-envai-extensions"),
                    header::HeaderValue::from_str(value)
                        .map_err(|_| Error::Parameter("X-Envai-Extensions".into()))?,
                );
            }
        }
        if sensitive {
            headers.insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-store"),
            );
        }
        headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static(match spec.kind {
                "sse" => "text/event-stream",
                "binary" => "*/*",
                _ => "application/json",
            }),
        );
        let method = Method::from_bytes(spec.method.as_bytes())
            .map_err(|_| Error::Config("invalid operation method"))?;
        let http = if matches!(self.scope, CredentialScope::Human(_)) && spec.public {
            &self.public_http
        } else {
            &self.http
        };
        let mut request = http.request(method, url).headers(headers);
        if spec.kind != "sse" {
            request = request.timeout(Duration::from_secs(60));
        }
        request = match (spec.body, payload) {
            ("", Payload::None) => request,
            ("json", Payload::Json(_)) if spec.billing => request
                .header(header::CONTENT_TYPE, "application/json")
                .body(billing_body.ok_or(Error::Body(spec.id))?),
            ("json", Payload::Json(data)) if !(scoped && spec.raw_callback) => {
                if !spec.project_inventory || scoped && spec.human && !spec.project_auth {
                    crate::contract::validate_scoped_schema(op, None, &data)?;
                }
                request.json(&data)
            }
            ("multipart", Payload::Multipart(form)) => request.multipart(form),
            (_, Payload::Raw(bytes, content_type)) if scoped && spec.raw_callback => request
                .header(header::CONTENT_TYPE, content_type)
                .body(bytes),
            _ => return Err(Error::Body(spec.id)),
        };
        let eligible = self.retry.retries > 0 && spec.method == "GET" && spec.kind == "json";
        let response = if eligible {
            let mut attempt = 0;
            loop {
                let read = request.try_clone().ok_or(Error::Body(spec.id))?;
                let response = read.send().await?;
                if !matches!(response.status().as_u16(), 429 | 502 | 503 | 504)
                    || attempt >= self.retry.retries
                {
                    break response;
                }
                let delay = self
                    .retry
                    .delay(attempt, response.headers().get(header::RETRY_AFTER));
                drop(response);
                tokio::time::sleep(delay).await;
                attempt += 1;
            }
        } else {
            request.send().await?
        };
        if response.status().is_success() {
            if scoped && !spec.statuses.contains(&response.status().as_u16()) {
                return Err(Error::Protocol("unexpected scoped success status"));
            }
            if scoped
                && spec.kind == "json"
                && !response
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|v| {
                        v.split(';')
                            .next()
                            .is_some_and(|m| m.trim().eq_ignore_ascii_case("application/json"))
                    })
            {
                return Err(Error::Protocol("unexpected scoped JSON media type"));
            }
            if legacy {
                let versions: Vec<_> = response
                    .headers()
                    .get_all("x-envai-contract-version")
                    .iter()
                    .collect();
                if !versions.is_empty() && (versions.len() != 1 || versions[0] != "2") {
                    return Err(Error::Protocol("incorrect legacy contract acknowledgment"));
                }
            }
            return Ok(response);
        }
        let status = response.status().as_u16();
        if sensitive {
            // Only the canonical, bounded code of a protected-context response
            // may affect recovery. Neither arbitrary strings nor response
            // details/headers are returned or attached to the error.
            let mut code = if status == 404 {
                "not_found"
            } else {
                "http_error"
            };
            if matches!(
                op,
                Operation::RecoverProtectedContext | Operation::SendChatMessage
            ) {
                let mut body = Vec::new();
                let mut chunks = response.bytes_stream();
                let mut complete = true;
                while let Some(chunk) = chunks.next().await {
                    match chunk {
                        Ok(chunk) if chunk.len() <= 32768 - body.len() => {
                            body.extend_from_slice(&chunk)
                        }
                        _ => {
                            complete = false;
                            break;
                        }
                    }
                }
                if complete {
                    if let Ok(value) = serde_json::from_slice::<Value>(&body) {
                        let exact = |value: &Value, name: &str| {
                            value.as_object().is_some_and(|fields| {
                                !fields
                                    .keys()
                                    .any(|key| key != name && key.eq_ignore_ascii_case(name))
                            })
                        };
                        if exact(&value, "error")
                            && value.get("error").is_some_and(|v| exact(v, "code"))
                        {
                            code = match (
                                op,
                                status,
                                value.pointer("/error/code").and_then(Value::as_str),
                            ) {
                                (
                                    Operation::RecoverProtectedContext,
                                    409 | 503,
                                    Some("protected_context_unavailable"),
                                ) => "protected_context_unavailable",
                                (
                                    Operation::SendChatMessage,
                                    422,
                                    Some("invalid_protected_context"),
                                ) => "invalid_protected_context",
                                (
                                    Operation::SendChatMessage,
                                    409,
                                    Some("protected_context_conflict"),
                                ) => "protected_context_conflict",
                                _ => code,
                            };
                        }
                    }
                }
            }
            return Err(Error::Api {
                status,
                code: code.into(),
                error_type: None,
                request_id: None,
            });
        }
        let request_id = response
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let mut body = Vec::new();
        let mut chunks = response.bytes_stream();
        while let Some(chunk) = chunks.next().await {
            let Ok(chunk) = chunk else {
                break;
            };
            if chunk.len() > 32768 - body.len() {
                break;
            }
            body.extend_from_slice(&chunk);
        }
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        let safe_field = |nested, top| {
            value
                .pointer(nested)
                .or_else(|| value.get(top))
                .and_then(Value::as_str)
                .filter(|s| {
                    !s.is_empty()
                        && s.len() <= 80
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
                })
                .map(str::to_owned)
        };
        let error_type = safe_field("/error/type", "type");
        let code = safe_field("/error/code", "code")
            .or_else(|| error_type.clone())
            .unwrap_or_else(|| "http_error".into());
        Err(Error::Api {
            status,
            code,
            error_type,
            request_id,
        })
    }

    pub(crate) async fn native_task_snapshot_raw(&self, params: Params) -> Result<Value, Error> {
        let response = self
            .dispatch(Operation::GetDetachedTask, params, Payload::None)
            .await?;
        bounded_json(response).await
    }

    pub(crate) async fn native_task_features(&self) -> Result<Vec<String>, Error> {
        let params = Params {
            headers: [("X-Envai-Extensions".into(), "native-tasks-v1".into())].into(),
            ..Default::default()
        };
        let response = self
            .dispatch(Operation::GetCapabilities, params, Payload::None)
            .await?;
        let acknowledged = |name, expected| {
            let values: Vec<_> = response.headers().get_all(name).iter().collect();
            values.len() == 1 && values[0] == expected
        };
        if !acknowledged("x-envai-contract-version", "3")
            || !acknowledged("x-envai-extensions", "native-tasks-v1")
        {
            return Err(Error::Protocol("missing native ATP v3 acknowledgment"));
        }
        let document = bounded_json(response).await?;
        if document.get("protocol_version").and_then(Value::as_u64) != Some(3)
            || document.get("contract_version").and_then(Value::as_u64) != Some(3)
            || !document
                .get("supported_contract_versions")
                .and_then(Value::as_array)
                .is_some_and(|versions| versions.iter().any(|entry| entry.as_u64() == Some(3)))
            || document.get("legacy_v2_mode").and_then(Value::as_str)
                != Some("historical_reads_replay_only")
        {
            return Err(Error::Protocol("capabilities did not negotiate ATP v3"));
        }
        crate::contract::capability_features(&document)
    }

    pub(crate) async fn privacy_capabilities(&self) -> Result<Vec<String>, Error> {
        let response = self
            .dispatch(Operation::GetCapabilities, Params::default(), Payload::None)
            .await
            .map_err(|err| match err {
                Error::Api { status, .. } => Error::Api {
                    status,
                    code: "http_error".into(),
                    error_type: None,
                    request_id: None,
                },
                other => other,
            })?;
        let document = bounded_json(response).await?;
        if document.get("protocol_version").and_then(Value::as_u64) != Some(3)
            || document.get("contract_version").and_then(Value::as_u64) != Some(3)
        {
            return Err(Error::Protocol("capabilities did not negotiate ATP v3"));
        }
        crate::contract::capability_features(&document)
    }

    pub async fn json<T: DeserializeOwned>(
        &self,
        op: Operation,
        mut params: Params,
        payload: Payload,
    ) -> Result<T, Error> {
        self.ensure_scope(op)?;
        if op.spec().kind != "json" {
            return Err(Error::Body(op.spec().id));
        }
        if matches!(
            op,
            Operation::CreateProjectTool | Operation::UpdateProjectTool
        ) {
            if let Payload::Json(data) = &payload {
                if data.get("pii").is_some() {
                    let definition = if op == Operation::CreateProjectTool {
                        "ProjectToolCreateRequest"
                    } else {
                        "ProjectToolUpdateRequest"
                    };
                    crate::contract::validate_schema(definition, data)?;
                    let features = self.privacy_capabilities().await?;
                    if !features.iter().any(|f| f == "tool_pii_policy_v1") {
                        return Err(Error::Unsupported("tool_pii_policy_v1"));
                    }
                }
            }
        }
        if let Some((definition, required)) = crate::contract::native_mutation(op) {
            let Payload::Json(data) = &payload else {
                return Err(Error::Body(op.id()));
            };
            crate::contract::validate_schema(definition, data)?;
            let features = self.native_task_features().await?;
            for feature in required {
                if !features.iter().any(|f| f == feature) {
                    return Err(Error::Unsupported(feature));
                }
            }
            if op == Operation::ClassifyChoice {
                let mut labels = std::collections::BTreeSet::new();
                if data.get("context").is_none_or(Value::is_null)
                    || data
                        .get("choices")
                        .and_then(Value::as_array)
                        .is_none_or(|entries| {
                            !entries.iter().all(|entry| {
                                entry
                                    .get("label")
                                    .and_then(Value::as_str)
                                    .is_some_and(|label| labels.insert(label))
                            })
                        })
                {
                    return Err(Error::Protocol(
                        "classification requires non-null context and unique choices",
                    ));
                }
            }
            for (needed, feature) in [
                (
                    data.get("strict_model") == Some(&Value::Bool(true)),
                    "strict_model",
                ),
                (
                    data.get("notify_origin").is_some(),
                    "delegation_notify_origin",
                ),
                (
                    op == Operation::DeliverWorkflowResult
                        && data
                            .get("origin_turn_id")
                            .and_then(Value::as_str)
                            .is_none_or(str::is_empty),
                    "originless_deliveries",
                ),
            ] {
                if needed && !features.iter().any(|f| f == feature) {
                    return Err(Error::Unsupported(feature));
                }
            }
            params
                .headers
                .insert("X-Envai-Extensions".into(), "native-tasks-v1".into());
        }
        let client_turn_digest = if op == Operation::SendChatMessageWithModel {
            let Payload::Json(data) = &payload else {
                return Err(Error::Parameter("client_turn_context".into()));
            };
            crate::contract::validate_schema("ChatMessageWithModelRequest", data)?;
            if params
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key"))
                .is_none_or(|(_, key)| key.trim().is_empty())
            {
                return Err(Error::Parameter("Idempotency-Key".into()));
            }
            let features = if crate::contract::native_extension(&params) {
                self.native_task_features().await?
            } else {
                self.privacy_capabilities().await?
            };
            if !features.iter().any(|f| f == "client_turn_context_v1") {
                return Err(Error::Unsupported("client_turn_context_v1"));
            }
            use sha2::{Digest, Sha256};
            let canonical = serde_json_canonicalizer::to_vec(&data["client_turn_context"])
                .map_err(|_| Error::Parameter("client_turn_context".into()))?;
            Some(format!("{:x}", Sha256::digest(canonical)))
        } else {
            None
        };
        let attachments = if op == Operation::SendChatMessage {
            match &payload {
                Payload::Json(data) => data
                    .get("attachment_ids")
                    .and_then(Value::as_array)
                    .filter(|ids| !ids.is_empty())
                    .cloned(),
                _ => None,
            }
        } else {
            None
        };
        if attachments.is_some()
            && params
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key"))
                .is_none_or(|(_, key)| key.trim().is_empty())
        {
            return Err(Error::Parameter("Idempotency-Key".into()));
        }
        let privacy = if op == Operation::SendChatMessage {
            if let Payload::Json(body) = &payload {
                if let Some(model) = body.get("model") {
                    if !model
                        .as_str()
                        .is_some_and(|m| !m.is_empty() && m.trim() == m)
                    {
                        return Err(Error::Parameter("model".into()));
                    }
                }
                let mode = crate::privacy::message(body).map_err(Error::Privacy)?;
                if (body.get("protected_context").is_some()
                    || body.get("resume_after_seq").is_some())
                    && params
                        .headers
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case("idempotency-key"))
                        .is_none_or(|(_, key)| key.trim().is_empty())
                {
                    return Err(Error::Parameter("Idempotency-Key".into()));
                }
                if mode.protected || attachments.is_some() || body.get("tool_pii_fields").is_some()
                {
                    let features = if crate::contract::native_extension(&params) {
                        self.native_task_features().await?
                    } else {
                        self.privacy_capabilities().await?
                    };
                    if attachments.is_some()
                        && !features.iter().any(|feature| feature == "chat_attachments")
                    {
                        return Err(Error::Unsupported("chat_attachments"));
                    }
                    crate::privacy::check_capabilities(mode, &features).map_err(Error::Privacy)?;
                    for (field, feature) in [
                        ("protected_context", "protected_client_context_v1"),
                        ("resume_after_seq", "protected_client_context_v1"),
                        ("tool_pii_fields", "tool_pii_policy_v1"),
                    ] {
                        if body.get(field).is_some() && !features.iter().any(|f| f == feature) {
                            return Err(Error::Unsupported(feature));
                        }
                    }
                }
                Some(mode)
            } else {
                None
            }
        } else {
            None
        };
        let protected_turn = if op == Operation::RecoverProtectedContext {
            let turn = params
                .query
                .get("turn_id")
                .and_then(|v| if v.len() == 1 { v.first() } else { None })
                .filter(|t| !t.is_empty())
                .ok_or_else(|| Error::Parameter("turn_id".into()))?
                .clone();
            let features = self.privacy_capabilities().await?;
            if !features
                .iter()
                .any(|feature| feature == "protected_client_context_v1")
            {
                return Err(Error::Unsupported("protected_client_context_v1"));
            }
            Some(turn)
        } else {
            None
        };
        let recovery = if op == Operation::RecoverChatDictionary {
            let features = self.privacy_capabilities().await?;
            crate::privacy::check_capabilities(
                crate::privacy::Privacy {
                    protected: true,
                    protected_attachments: false,
                },
                &features,
            )
            .map_err(Error::Privacy)?;
            Some((
                params
                    .path
                    .get("chat_id")
                    .cloned()
                    .ok_or_else(|| Error::Parameter("chat_id".into()))?,
                params.query.get("turn_id").and_then(|v| v.first()).cloned(),
            ))
        } else {
            None
        };
        if op == Operation::GetImageGeneration {
            if let Some(flag) = params.query.get_mut("require_encryption") {
                match flag.as_slice() {
                    [value] if value == "true" || value == "1" => *flag = vec!["1".into()],
                    [value] if value == "false" || value == "0" => {
                        params.query.remove("require_encryption");
                    }
                    _ => return Err(Error::Parameter("require_encryption".into())),
                }
            }
        }
        let response = self.dispatch(op, params, payload).await?;
        let status = response.status().as_u16();
        let sensitive = privacy.is_some_and(|mode| mode.protected)
            || recovery.is_some()
            || protected_turn.is_some();
        let value = match bounded_json(response).await {
            Err(Error::Json(_)) if sensitive => {
                return Err(Error::Privacy(
                    "invalid privacy response; mutation outcome may be unknown",
                ))
            }
            result => result?,
        };
        if let Some(expected) = &client_turn_digest {
            if status != 202
                || value
                    .get("client_turn_context_digest")
                    .and_then(Value::as_str)
                    != Some(expected.as_str())
            {
                return Err(Error::Protocol(
                    "invalid client turn context acceptance; mutation outcome may be unknown",
                ));
            }
        }
        if op == Operation::GetCapabilitiesLegacy
            && value.get("protocol_version").and_then(Value::as_u64) != Some(2)
        {
            return Err(Error::Protocol(
                "legacy capabilities did not advertise protocol 2",
            ));
        }
        if let Some(expected) = &attachments {
            let mismatch = value.get("attachment_ids").and_then(Value::as_array) != Some(expected)
                || value.as_object().is_some_and(|fields| {
                    fields.keys().any(|key| {
                        key != "attachment_ids" && key.eq_ignore_ascii_case("attachment_ids")
                    })
                });
            if mismatch {
                return Err(Error::Protocol(
                    "message acceptance omitted or changed attachments; outcome is unknown",
                ));
            }
        }
        if privacy.is_some_and(|mode| mode.protected) {
            crate::privacy::check_acceptance(status, &value).map_err(Error::Privacy)?;
        }
        if let Some(turn) = protected_turn {
            if status != 200
                || value.get("turn_id").and_then(Value::as_str) != Some(turn.as_str())
                || crate::contract::validate_schema("ProtectedContextResponse", &value).is_err()
            {
                return Err(Error::Privacy("invalid protected context or turn identity"));
            }
        }
        if let Some((chat, turn)) = recovery {
            if status != 200 {
                return Err(Error::Privacy("invalid dictionary response status"));
            }
            crate::privacy::check_recovery(&value, &chat, turn.as_deref())
                .map_err(Error::Privacy)?;
        }
        let spec = op.spec();
        if !spec.project_inventory
            || !matches!(self.scope, CredentialScope::Project) && spec.human && !spec.project_auth
        {
            crate::contract::validate_scoped_schema(op, Some(status), &value)?;
        }
        let value = if op.spec().unwrap {
            match value {
                Value::Object(mut object) => object
                    .remove("data")
                    .ok_or(Error::Protocol("missing data envelope"))?,
                _ => return Err(Error::Protocol("invalid data envelope")),
            }
        } else {
            value
        };
        if let Some(definition) = crate::contract::native_response(op) {
            crate::contract::validate_schema(definition, &value)?;
        }
        match serde_json::from_value(value) {
            Err(_) if sensitive => Err(Error::Privacy("invalid privacy response shape")),
            result => Ok(result?),
        }
    }

    pub async fn empty(
        &self,
        op: Operation,
        params: Params,
        payload: Payload,
    ) -> Result<(), Error> {
        if op.spec().kind != "empty" {
            return Err(Error::Body(op.spec().id));
        }
        if op == Operation::ResolveChatTool {
            if let Payload::Json(data) = &payload {
                if data.get("pii_fields").is_some() {
                    crate::contract::validate_schema("ToolOutputRequest", data)?;
                    let features = self.privacy_capabilities().await?;
                    if !features.iter().any(|f| f == "tool_pii_policy_v1") {
                        return Err(Error::Unsupported("tool_pii_policy_v1"));
                    }
                }
            }
        }
        self.dispatch(op, params, payload).await.map(|_| ())
    }

    pub async fn download(
        &self,
        op: Operation,
        params: Params,
        payload: Payload,
    ) -> Result<Response, Error> {
        if op.spec().kind != "binary" {
            return Err(Error::Body(op.spec().id));
        }
        self.dispatch(op, params, payload).await
    }

    pub async fn events(&self, op: Operation, params: Params) -> Result<EventStream, Error> {
        self.ensure_scope(op)?;
        if op.spec().kind != "sse" {
            return Err(Error::Body(op.spec().id));
        }
        if op == Operation::StreamChatEvents && crate::contract::native_extension(&params) {
            self.native_task_features().await?;
        }
        let response = self.dispatch(op, params, Payload::None).await?;
        if !response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|x| x.to_str().ok())
            .is_some_and(|x| {
                x.split(';')
                    .next()
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case("text/event-stream"))
            })
        {
            return Err(Error::EventStream);
        }
        use futures_util::stream::unfold;
        let legacy = op == Operation::StreamChatEventsLegacy;
        let stream = unfold(
            (
                response.bytes_stream().boxed(),
                crate::sse::Decoder::default(),
                Vec::new(),
                0,
                false,
            ),
            move |(mut stream, mut decoder, mut bytes, mut offset, stopped)| async move {
                if stopped {
                    return None;
                }
                loop {
                    if offset == bytes.len() {
                        bytes = match stream.next().await {
                            Some(Ok(chunk)) => chunk.to_vec(),
                            Some(Err(error)) => {
                                return Some((
                                    Err(Error::from(error)),
                                    (stream, decoder, bytes, offset, true),
                                ))
                            }
                            None => return None,
                        };
                        offset = 0;
                        continue;
                    }
                    let byte = bytes[offset];
                    offset += 1;
                    match decoder.feed(byte) {
                        Ok(None) => {}
                        Ok(Some(event))
                            if legacy && event.data.get("v").and_then(Value::as_u64) != Some(2) =>
                        {
                            return Some((
                                Err(Error::Protocol("legacy stream returned a non-v2 event")),
                                (stream, decoder, bytes, offset, true),
                            ));
                        }
                        Ok(Some(event)) => {
                            return Some((Ok(event), (stream, decoder, bytes, offset, false)))
                        }
                        Err(error) => {
                            return Some((Err(error), (stream, decoder, bytes, offset, true)))
                        }
                    }
                }
            },
        );
        Ok(Box::pin(stream))
    }
}
impl Client {
    /// Fetches image status without accepting plaintext when encryption is required.
    pub async fn get_image_generation(
        &self,
        params: Params,
    ) -> Result<crate::models::ImageGenerationStatusRecord, Error> {
        self.json(Operation::GetImageGeneration, params, Payload::None)
            .await
    }
}
async fn bounded_json(response: Response) -> Result<Value, Error> {
    const LIMIT: usize = 8 * 1024 * 1024;
    if response
        .content_length()
        .is_some_and(|size| size > LIMIT as u64)
    {
        return Err(Error::ResponseTooLarge);
    }
    let mut body = Vec::new();
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk?;
        if chunk.len() > LIMIT - body.len() {
            return Err(Error::ResponseTooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(serde_json::from_slice(&body)?)
}
