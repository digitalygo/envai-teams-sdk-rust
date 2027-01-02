use envai_teams_sdk::{Client, Error, Operation, Params, Payload};
use futures_util::StreamExt;
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn server(response: &'static str) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let capture = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = Vec::new();
        let mut piece = [0; 4096];
        loop {
            let n = socket.read(&mut piece).await.unwrap();
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&piece[..n]);
            if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let headers = String::from_utf8_lossy(&buf[..end]).to_ascii_lowercase();
                let len = headers
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length: "))
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(0);
                if buf.len() >= end + 4 + len {
                    break;
                }
            }
        }
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        let response = format!(
            "{headers}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        socket.write_all(response.as_bytes()).await.unwrap();
        String::from_utf8(buf).unwrap()
    });
    (base, capture)
}

#[test]
fn public_operation_ids_are_exhaustive() {
    let manifest: Vec<Value> =
        serde_json::from_str(include_str!("../contracts/operations.json")).unwrap();
    let mut expected = manifest
        .iter()
        .map(|op| op["id"].as_str().unwrap())
        .collect::<Vec<_>>();
    let actual = Operation::PROJECT_INVENTORY
        .iter()
        .map(|op| op.id())
        .collect::<Vec<_>>();
    assert_eq!(expected.len(), 94);
    expected.push("sendChatMessageWithModel");
    assert_eq!(expected.len(), 95);
    assert_eq!(actual, expected);
}

#[tokio::test]
async fn chat_uses_atp_and_no_proof_for_ordinary_turn() {
    let (base, capture) = server(
        "HTTP/1.1 202 Accepted\r\nContent-Type: application/json\r\n\r\n{\"turn_id\":\"turn_01\"}",
    )
    .await;
    let client = Client::new(&base, Some("fixture-key"), Some("fixture-project")).unwrap();
    let mut params = Params::default();
    params.path.insert("chat_id".into(), "c/x".into());
    params
        .headers
        .insert("Idempotency-Key".into(), "retry-1".into());
    let output: Value = client
        .json(
            Operation::SendChatMessage,
            params,
            Payload::json(json!({"message":"hello"})).unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(output["turn_id"], "turn_01");
    let request = capture.await.unwrap();
    assert!(request.starts_with("POST /api/v1/atp/v3/chats/c%2Fx/messages HTTP/1.1\r\n"));
    let lower = request.to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer fixture-key"));
    assert!(lower.contains("x-envai-contract-version: 3"));
    assert!(lower.contains("idempotency-key: retry-1"));
    assert!(!lower.contains("x-envai-turn-proof"));
    assert!(request.contains("hello"));
}

#[tokio::test]
async fn emits_unknown_sse_events_and_resumes_by_cursor() {
    let (base, capture) = server("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n: ping\nid: 9\nevent: agent.new\ndata: {\"v\":3,\"id\":\"evt_01j5abcdefghjkmnpqrstvwxyz\",\"seq\":9,\"ts\":\"2026-01-01T00:00:00Z\",\"chat_id\":\"cht_01j5abcdefghjkmnpqrstvwxyz\",\"turn_id\":null,\"agent\":null,\"type\":\"agent.new\",\"data\":{\"x\":4}}\n\n").await;
    let client = Client::new(&base, Some("fixture-key"), None).unwrap();
    let mut params = Params::default();
    params.path.insert("chat_id".into(), "chat_1".into());
    params.query.insert("after".into(), vec!["8".into()]);
    let mut stream = client
        .events(Operation::StreamChatEvents, params)
        .await
        .unwrap();
    let event = stream.next().await.unwrap().unwrap();
    assert_eq!(
        (
            event.id.as_str(),
            event.kind.as_str(),
            event.data["data"]["x"].as_i64()
        ),
        ("9", "agent.new", Some(4))
    );
    assert!(stream.next().await.is_none());
    assert!(capture
        .await
        .unwrap()
        .starts_with("GET /api/v1/atp/v3/chats/chat_1/events?after=8 HTTP/1.1"));
}

#[tokio::test]
async fn ignores_credentials_on_public_jwks() {
    let (base, capture) =
        server("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"keys\":[]}").await;
    let client = Client::new(&base, Some("fixture-key"), Some("fixture-project")).unwrap();
    let output: Value = client
        .json(Operation::GetJwks, Params::default(), Payload::None)
        .await
        .unwrap();
    assert_eq!(output["keys"], json!([]));
    let req = capture.await.unwrap();
    assert!(req.starts_with("GET /.well-known/jwks.json HTTP/1.1"));
    assert!(!req.to_ascii_lowercase().contains("authorization:"));
    assert!(!req.to_ascii_lowercase().contains("x-envai-project-id:"));
}

#[tokio::test]
async fn propagates_http_status_and_sanitized_code() {
    let (base, capture) = server("HTTP/1.1 404 Not Found\r\nX-Request-Id: req_1\r\n\r\n{\"error\":{\"code\":\"not_found\",\"message\":\"private detail\"}}").await;
    let client = Client::new(&base, Some("fixture-key"), None).unwrap();
    let mut params = Params::default();
    params.path.insert("chat_id".into(), "missing".into());
    params
        .path
        .insert("workspace_id".into(), "workspace_fixture".into());
    let err = client
        .json::<Value>(Operation::GetChat, params, Payload::None)
        .await
        .unwrap_err();
    assert!(
        matches!(err, Error::Api { status: 404, ref code, request_id: Some(ref id), .. } if code == "not_found" && id == "req_1")
    );
    assert!(!format!("{err:?}").contains("private detail"));
    capture.await.unwrap();
}

#[tokio::test]
async fn project_key_management_fails_locally() {
    let client = Client::new("https://example.invalid/api/v1", Some("fixture-key"), None).unwrap();
    assert!(matches!(
        client
            .json::<Value>(Operation::ListApiKeys, Params::default(), Payload::None)
            .await,
        Err(Error::Unsupported("listApiKeys"))
    ));
}

#[tokio::test]
async fn model_catalog_accepts_explicit_null_defaults() {
    for (response, expected) in [
        (
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":null,\"subagent\":null}}",
            json!({"orchestrator": null, "subagent": null}),
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":\"model/orchestrator\",\"subagent\":null}}",
            json!({"orchestrator": "model/orchestrator", "subagent": null}),
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":null,\"subagent\":\"model/subagent\"}}",
            json!({"orchestrator": null, "subagent": "model/subagent"}),
        ),
        (
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":\"model/orchestrator\",\"subagent\":\"model/subagent\"}}",
            json!({"orchestrator": "model/orchestrator", "subagent": "model/subagent"}),
        ),
    ] {
        let (base, capture) = server(response).await;
        let client = Client::new(&base, Some("fixture-key"), None).unwrap();
        let catalog = client.list_models(Params::default()).await.unwrap();
        assert_eq!(catalog.object, "list");
        assert!(catalog.data.is_empty());
        assert_eq!(serde_json::to_value(catalog.defaults).unwrap(), expected);
        assert!(capture.await.unwrap().starts_with("GET /api/v1/models HTTP/1.1"));
    }
}

#[tokio::test]
async fn model_catalog_rejects_missing_or_malformed_defaults() {
    for response in [
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[]}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":null}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"subagent\":null}}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":null}}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":42,\"subagent\":null}}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":null,\"subagent\":false}}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":[],\"subagent\":null}}",
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"object\":\"list\",\"data\":[],\"defaults\":{\"orchestrator\":null,\"subagent\":{}}}",
    ] {
        let (base, capture) = server(response).await;
        let client = Client::new(&base, Some("fixture-key"), None).unwrap();
        assert!(matches!(client.list_models(Params::default()).await, Err(Error::Json(_))));
        assert!(capture.await.unwrap().starts_with("GET /api/v1/models HTTP/1.1"));
    }
}
