use std::{collections::BTreeMap, sync::Arc, time::Duration};

use envai_teams_sdk::{
    models::{TeamDelegationReceipt, TeamDelegationRequest},
    waiters::{DelegatedJobIdentity, PollOptions, WaitError},
    Client, Error,
};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    sync::{mpsc, Mutex},
    task::JoinHandle,
    time::{sleep, timeout},
};

type Capture = Arc<Mutex<Vec<(String, String)>>>;

struct Server {
    client: Client,
    seen: Capture,
    task_read: mpsc::UnboundedReceiver<()>,
    handle: JoinHandle<()>,
}

async fn start(case: Value, corpus: &Value, deadline_ms: u64) -> Server {
    let docs = corpus["capability_documents"].clone();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let seen: Capture = Arc::default();
    let capture = seen.clone();
    let (observed, task_read) = mpsc::unbounded_channel();
    let handle = tokio::spawn(async move {
        let routes = case["routes"].as_array().unwrap().clone();
        let mut positions = BTreeMap::<String, usize>::new();
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut chunks = Vec::new();
            while !chunks.ends_with(b"\r\n\r\n") {
                let mut part = [0; 2048];
                let len = socket.read(&mut part).await.unwrap();
                if len == 0 {
                    break;
                }
                chunks.extend_from_slice(&part[..len]);
                assert!(chunks.len() < 32 * 1024);
            }
            if chunks.is_empty() {
                continue;
            }
            let request = String::from_utf8(chunks).unwrap();
            let mut first = request.lines().next().unwrap().split_ascii_whitespace();
            let method = first.next().unwrap();
            let request_path = first.next().unwrap();
            let path = request_path.strip_prefix("/api/v1").unwrap_or(request_path);
            let lower = request.to_ascii_lowercase();
            capture.lock().await.push((path.into(), lower));
            if path.contains("/tasks/") {
                let _ = observed.send(());
            }
            let response = routes
                .iter()
                .find(|r| r["method"] == method && r["path"] == path)
                .and_then(|route| {
                    let responses = route["responses"].as_array()?;
                    let index = positions.entry(path.into()).or_default();
                    let value = responses.get(*index).or_else(|| {
                        (route["repeat_last"] == true)
                            .then(|| responses.last())
                            .flatten()
                    });
                    *index += 1;
                    value.cloned()
                })
                .unwrap_or_else(|| json!({"status":599,"body":{}}));
            if response["after_deadline"] == true {
                sleep(Duration::from_millis(deadline_ms + 30)).await;
            }
            let mut output = format!(
                "HTTP/1.1 {} Fixture\r\nConnection: close\r\n",
                response["status"].as_u64().unwrap()
            );
            if let Some(headers) = response["headers"].as_object() {
                for (key, value) in headers {
                    output.push_str(&format!("{key}: {}\r\n", value.as_str().unwrap()));
                }
            }
            let body = if let Some(key) = response["body_ref"].as_str() {
                docs[key.strip_prefix("capability_documents/").unwrap()].to_string()
            } else {
                response["body"].to_string()
            };
            output.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
            let _ = socket.write_all(output.as_bytes()).await;
        }
    });
    let client = Client::new(&base, Some("synthetic-key"), None).unwrap();
    Server {
        client,
        seen,
        task_read,
        handle,
    }
}

fn resolve(value: &Value, constants: &Value) -> Value {
    match value {
        Value::String(s) => s
            .strip_prefix("$constants.")
            .map(|path| constants[path].clone())
            .unwrap_or_else(|| value.clone()),
        Value::Array(values) => Value::Array(
            values
                .iter()
                .map(|value| resolve(value, constants))
                .collect(),
        ),
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .map(|(key, value)| (key.to_owned(), resolve(value, constants)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

async fn run_job(
    client: Client,
    mode: String,
    args: Value,
    options: PollOptions,
) -> Result<envai_teams_sdk::models::DetachedTaskSnapshot, WaitError> {
    let chat = args["chat_id"].as_str().unwrap();
    let task = args["task_id"].as_str().unwrap();
    if mode == "independent" {
        return client.wait_independent_job(chat, task, options).await;
    }
    assert_eq!(mode, "delegated");
    let receipt: TeamDelegationReceipt = serde_json::from_value(args["receipt"].clone()).unwrap();
    let request = args["request"]["origin_turn_id"]
        .as_str()
        .map(|origin| TeamDelegationRequest {
            workspace_id: "fixture-workspace".into(),
            event_id: "fixture-event".into(),
            origin_turn_id: origin.into(),
            target_chat_id: receipt.target_chat_id.clone(),
            prompt: "fixture only".into(),
            notify_origin: None,
            strict_model: None,
        });
    client
        .resume_delegated_job(
            chat,
            task,
            DelegatedJobIdentity {
                receipt: &receipt,
                request: request.as_ref(),
            },
            options,
        )
        .await
}

#[tokio::test]
async fn shipped_job_waiter_parity_corpus() {
    let corpus: Value =
        serde_json::from_str(include_str!("fixtures/sdk-parity-accepted.json")).unwrap();
    let mut executed = 0;
    for case in corpus["cases"].as_array().unwrap() {
        if case["client"]["entry"]["kind"] != "waiter" {
            continue;
        }
        let id = case["id"].as_str().unwrap();
        let deadline = case["harness"]["timeout_ms"].as_u64().unwrap_or(2000);
        let options = PollOptions {
            interval: Duration::from_millis(
                case["harness"]["poll_interval_ms"].as_u64().unwrap_or(10),
            ),
            timeout: Duration::from_millis(deadline),
        };
        let mut server = start(case.clone(), &corpus, deadline).await;
        let call = run_job(
            server.client.clone(),
            case["client"]["entry"]["mode"].as_str().unwrap().into(),
            resolve(&case["client"]["arguments"], &corpus["constants"]),
            options,
        );
        let expect = &case["expect"];
        if expect["error"]["category"] == "cancelled" {
            let task = tokio::spawn(call);
            timeout(Duration::from_secs(2), server.task_read.recv())
                .await
                .unwrap()
                .unwrap();
            task.abort();
            assert!(task.await.unwrap_err().is_cancelled(), "{id}");
        } else {
            let result = call.await;
            match expect["outcome"].as_str().unwrap() {
                "success" => {
                    let actual =
                        serde_json::to_value(result.unwrap_or_else(|e| panic!("{id}: {e:?}")))
                            .unwrap();
                    for marker in expect["match"].as_array().into_iter().flatten() {
                        assert_eq!(
                            &actual[marker["path"].as_str().unwrap()],
                            &marker["equals"],
                            "{id}"
                        );
                    }
                    for absent in expect["absent"].as_array().into_iter().flatten() {
                        assert!(actual.get(absent.as_str().unwrap()).is_none(), "{id}");
                    }
                }
                "error" => {
                    let actual = result.unwrap_err();
                    let expected = &expect["error"];
                    match (expected["category"].as_str().unwrap(), &actual) {
                        ("protocol", WaitError::Protocol(reason)) => {
                            assert_eq!(Some(*reason), expected["reason"].as_str(), "{id}")
                        }
                        ("compatibility", WaitError::Capability(_)) => assert_eq!(
                            actual.to_string(),
                            expected["reason"].as_str().unwrap(),
                            "{id}"
                        ),
                        ("api", WaitError::Request(Error::Api { status, code, .. })) => {
                            assert_eq!(
                                Some(u64::from(*status)),
                                expected["http_status"].as_u64(),
                                "{id}"
                            );
                            assert_eq!(
                                Some(code.as_str()),
                                expected["error_code"].as_str(),
                                "{id}"
                            );
                        }
                        ("timeout", WaitError::Timeout) => (),
                        _ => panic!("{id}: unexpected error {actual:?}"),
                    }
                }
                other => panic!("{id}: unexpected case outcome {other}"),
            }
        }
        server.handle.abort();
        let seen = server.seen.lock().await;
        assert!(!seen.is_empty(), "{id}");
        for (path, request) in seen.iter() {
            assert!(
                path == "/atp/v3/capabilities" || path.contains("/tasks/"),
                "{id}: {path}"
            );
            assert!(request.starts_with("get "), "{id}");
            assert!(request.contains("x-envai-contract-version: 3\r\n"), "{id}");
            assert!(
                request.contains("x-envai-extensions: native-tasks-v1\r\n"),
                "{id}"
            );
        }
        if let Some(max) = expect["wire"]["max_task_reads"].as_u64() {
            assert!(
                seen.iter()
                    .filter(|(path, _)| path.contains("/tasks/"))
                    .count() as u64
                    <= max,
                "{id}"
            );
        }
        if let Some(max) = expect["wire"]["max_requests"].as_u64() {
            assert!(seen.len() as u64 <= max, "{id}");
        }
        executed += 1;
    }
    assert_eq!(executed, 23);
}
