use envai_teams_sdk::{
    attachments::AttachmentMode, wire::WireEvent, Client, Error, Operation, Params, Payload,
};
use futures_util::StreamExt;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::Mutex,
};

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    headers: BTreeMap<String, String>,
    body: String,
}

struct Harness {
    client: Client,
    seen: Arc<Mutex<Vec<Request>>>,
    task: tokio::task::JoinHandle<()>,
}
impl Drop for Harness {
    fn drop(&mut self) {
        self.task.abort();
    }
}

async fn start(case: &Value, corpus: &Value, project: Option<&str>) -> Harness {
    let docs = corpus["capability_documents"].clone();
    let routes = case["routes"].as_array().unwrap().clone();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen: Arc<Mutex<Vec<Request>>> = Arc::default();
    let capture = seen.clone();
    let task = tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut raw = Vec::new();
            let request = loop {
                let mut piece = [0; 4096];
                let count = socket.read(&mut piece).await.unwrap();
                if count == 0 {
                    break None;
                }
                raw.extend_from_slice(&piece[..count]);
                assert!(raw.len() <= 65536);
                if let Some(head) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head_end = head + 4;
                    let head = std::str::from_utf8(&raw[..head]).unwrap();
                    let mut lines = head.lines();
                    let mut first = lines.next().unwrap().split_ascii_whitespace();
                    let method = first.next().unwrap().to_string();
                    let address = first.next().unwrap();
                    let (path, query) = address.split_once('?').unwrap_or((address, ""));
                    let path = path.strip_prefix("/api/v1").unwrap_or(path).to_string();
                    let headers: BTreeMap<_, _> = lines
                        .filter_map(|line| line.split_once(':'))
                        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_string()))
                        .collect();
                    let body_len = headers
                        .get("content-length")
                        .and_then(|len| len.parse::<usize>().ok())
                        .unwrap_or(0);
                    if raw.len() < head_end + body_len {
                        continue;
                    }
                    break Some(Request {
                        method,
                        path,
                        query: url::form_urlencoded::parse(query.as_bytes())
                            .into_owned()
                            .collect(),
                        headers,
                        body: String::from_utf8_lossy(&raw[head_end..head_end + body_len])
                            .into_owned(),
                    });
                }
            };
            let Some(request) = request else {
                continue;
            };
            let response = routes
                .iter()
                .find(|r| r["method"] == request.method && r["path"] == request.path)
                .and_then(|r| r["responses"].as_array()?.first())
                .cloned()
                .unwrap_or_else(|| json!({"status":599,"body":{}}));
            capture.lock().await.push(request);
            let mut output = format!(
                "HTTP/1.1 {} Fixture\r\nConnection: close\r\n",
                response["status"].as_u64().unwrap()
            );
            if let Some(headers) = response["headers"].as_object() {
                for (key, value) in headers {
                    if !key.eq_ignore_ascii_case("connection") {
                        output.push_str(&format!("{key}: {}\r\n", value.as_str().unwrap()));
                    }
                }
            }
            let body =
                if let Some(frames) = response.pointer("/sse/frames").and_then(Value::as_array) {
                    frames
                        .iter()
                        .map(|value| value.as_str().unwrap())
                        .collect::<String>()
                } else if let Some(key) = response["body_ref"].as_str() {
                    docs[key.strip_prefix("capability_documents/").unwrap()].to_string()
                } else {
                    response["body"].to_string()
                };
            output.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
            let _ = socket.write_all(output.as_bytes()).await;
        }
    });
    Harness {
        client: Client::new(&base, Some("synthetic-key"), project).unwrap(),
        seen,
        task,
    }
}

fn resolve(value: &Value, constants: &Value) -> Value {
    match value {
        Value::Array(values) => values
            .iter()
            .map(|value| resolve(value, constants))
            .collect(),
        Value::String(s) => s
            .strip_prefix("$constants.")
            .map_or_else(|| value.clone(), |key| constants[key].clone()),
        Value::Object(object) => Value::Object(
            object
                .iter()
                .map(|(key, value)| (key.clone(), resolve(value, constants)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

fn asserts(value: &Value, records: &Value) {
    for entry in records.as_array().into_iter().flatten() {
        let path = entry["path"].as_str().unwrap();
        let wanted = path.split('.').try_fold(value, |v, part| {
            if let Ok(index) = part.parse::<usize>() {
                v.get(index)
            } else {
                v.get(part)
            }
        });
        assert_eq!(wanted, Some(&entry["equals"]), "mismatch at {path}");
    }
}

fn required_wire(case: &Value, seen: &[Request]) {
    if case.pointer("/expect/wire/zero_wire") == Some(&Value::Bool(true))
        || case.pointer("/expect/error/must_not_send_request") == Some(&Value::Bool(true))
    {
        assert!(seen.is_empty());
    }
    let Some(set) = case
        .pointer("/request/assertions")
        .and_then(Value::as_array)
    else {
        return;
    };
    let request = seen
        .iter()
        .find(|r| case["request"]["path"] == r.path && case["request"]["method"] == r.method);
    let Some(request) = request else {
        assert_ne!(
            case["expect"]["outcome"], "success",
            "successful case did not send expected request"
        );
        return;
    };
    for assertion in set {
        let name = assertion["name"].as_str().unwrap_or("");
        let needle = format!("name=\"{name}\"");
        let expected = assertion["value"].as_str().unwrap_or("");
        let pointer = assertion["pointer"].as_str().unwrap_or("");
        match assertion["kind"].as_str().unwrap() {
            "header_present" => assert!(request.headers.contains_key(&name.to_ascii_lowercase())),
            "header_absent" => assert!(!request.headers.contains_key(&name.to_ascii_lowercase())),
            "header_equals" => assert_eq!(request.headers[&name.to_ascii_lowercase()], expected),
            "query_present" => assert!(request.query.contains_key(name)),
            "query_absent" => assert!(!request.query.contains_key(name)),
            "query_equals" => assert_eq!(request.query[name], expected),
            "multipart_part_present" => assert!(request.body.contains(&needle)),
            "multipart_part_absent" => assert!(!request.body.contains(&needle)),
            "multipart_part_equals" => assert!(request
                .body
                .contains(&format!("{needle}\r\n\r\n{expected}\r\n"))),
            "json_field_present" => assert!(serde_json::from_str::<Value>(&request.body)
                .unwrap()
                .pointer(pointer)
                .is_some()),
            "json_field_absent" => assert!(serde_json::from_str::<Value>(&request.body)
                .unwrap()
                .pointer(pointer)
                .is_none()),
            "json_field_equals" => assert_eq!(
                serde_json::from_str::<Value>(&request.body)
                    .unwrap()
                    .pointer(pointer),
                Some(&assertion["value"])
            ),
            kind => panic!("missing wire assertion {kind}"),
        }
    }
}

async fn execute(client: &Client, case: &Value, args: &Value) -> Result<Value, Error> {
    let entry = &case["client"]["entry"];
    let op = Operation::ALL
        .iter()
        .copied()
        .find(|op| entry["id"] == op.id())
        .unwrap();
    let mut params = Params::default();
    for key in ["workspace_id", "chat_id", "key_id"] {
        if let Some(value) = args[key].as_str() {
            params.path.insert(key.into(), value.into());
        }
    }
    for key in ["after", "turn_id"] {
        if let Some(value) = args.get(key).filter(|v| !v.is_null()) {
            params.query.insert(
                key.into(),
                vec![value
                    .as_str()
                    .map_or_else(|| value.to_string(), str::to_owned)],
            );
        }
    }
    for key in ["X-Envai-Extensions", "Idempotency-Key"] {
        if let Some(value) = case["request"]["headers"][key].as_str() {
            params.headers.insert(key.into(), value.into());
        }
    }
    if entry["kind"] == "stream" {
        let mut events = client.events(op, params).await?;
        let mut collected = Vec::new();
        while let Some(event) = events.next().await {
            collected.push(event?.data);
        }
        return Ok(Value::Array(collected));
    }
    if op == Operation::UploadChatAttachment {
        let part = envai_teams_sdk::multipart::Part::bytes(vec![
            0u8;
            args["file"]["bytes"].as_u64().unwrap()
                as usize
        ])
        .file_name(args["file"]["filename"].as_str().unwrap().to_string())
        .mime_str(args["file"]["content_type"].as_str().unwrap())
        .unwrap();
        let mode = match args["mode"].as_str() {
            Some("native") => Some(AttachmentMode::Native),
            Some("protected_text") => Some(AttachmentMode::ProtectedText),
            None => None,
            _ => unreachable!(),
        };
        return Ok(serde_json::to_value(
            client.upload_attachment(params, part, mode).await?,
        )?);
    }
    if op == Operation::DeleteApiKey {
        return client
            .empty(op, params, Payload::None)
            .await
            .map(|_| Value::Null);
    }
    let payload = if op == Operation::SendChatMessage {
        let mut body = args.as_object().unwrap().clone();
        for key in ["chat_id", "idempotency_key"] {
            body.remove(key);
        }
        Payload::Json(Value::Object(body))
    } else if op == Operation::CreateApiKey {
        Payload::Json(args.clone())
    } else {
        Payload::None
    };
    client.json(op, params, payload).await
}

#[tokio::test]
async fn frozen_non_job_corpus() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/sdk-parity-accepted.json")).unwrap();
    let cases: Vec<_> = corpus["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["client"]["entry"]["kind"] != "waiter")
        .collect();
    assert_eq!(cases.len(), 30);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        eprintln!("checking {id}");
        let args = resolve(&case["client"]["arguments"], &corpus["constants"]);
        let project = case["request"]["headers"]["X-Envai-Project-Id"].as_str();
        let harness = start(case, &corpus, project).await;
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(3),
            execute(&harness.client, case, &args),
        )
        .await
        .unwrap();
        required_wire(case, &harness.seen.lock().await);
        let expected = &case["expect"];
        if expected["outcome"] == "error" {
            let error = result.expect_err(id);
            if let Some(wanted) = expected["error"]["http_status"].as_u64() {
                let Error::Api {
                    status,
                    code,
                    error_type,
                    request_id,
                    ..
                } = error
                else {
                    panic!("{id}: got {error:?}");
                };
                assert_eq!(u64::from(status), wanted);
                if let Some(expected_code) = expected["error"]["error_code"].as_str() {
                    assert_eq!(code, expected_code);
                }
                if let Some(expected_type) = expected["error"]["error_type"].as_str() {
                    assert_eq!(error_type.as_deref(), Some(expected_type));
                }
                if expected["error"]["classification"] == "not_found" {
                    assert_eq!(code, "not_found");
                    assert!(error_type.is_none() && request_id.is_none());
                }
            } else {
                assert!(
                    matches!(error, Error::Privacy(_) | Error::Unsupported(_)),
                    "{id}: {error:?}"
                );
            }
            continue;
        }
        let actual = result.unwrap_or_else(|error| panic!("{id}: {error:?}"));
        asserts(&actual, &expected["match"]);
        for name in expected["present"].as_array().into_iter().flatten() {
            assert!(
                actual.get(name.as_str().unwrap()).is_some(),
                "{id} missing {name}"
            );
        }
        for item in expected["events"].as_array().into_iter().flatten() {
            let envelope = &actual[item["index"].as_u64().unwrap() as usize];
            asserts(envelope, &item["match"]);
            let wire = WireEvent::decode(envelope)
                .unwrap_or_else(|error| panic!("{id} invalid envelope: {error}"));
            if let Some(expected_typed) = item["typed"].as_bool() {
                let actual = wire
                    .typed_payload()
                    .unwrap_or_else(|error| panic!("{id} invalid typed payload: {error}"));
                assert_eq!(
                    !matches!(
                        actual,
                        envai_teams_sdk::event_models::TypedPayload::Unknown(_)
                    ),
                    expected_typed
                );
            }
            if let Some(task) = wire.task_event() {
                let payload = task
                    .typed_inner_payload()
                    .unwrap_or_else(|error| panic!("{id} invalid typed inner payload: {error}"));
                if task.inner_kind == "agent.artifact.mutation" {
                    assert!(matches!(
                        payload,
                        envai_teams_sdk::event_models::TypedPayload::AgentArtifactMutation(_)
                    ));
                }
            }
        }
    }
}
