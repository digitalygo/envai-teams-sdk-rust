use envai_teams_sdk::{models::*, Client, Params};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

const TURN: &str = "cmpl_01j5abcdefghjkmnpqrstvwxyz";
const CHAT: &str = "cht_01j5abcdefghjkmnpqrstvwxyz";
fn snapshot(turn: &str) -> Value {
    json!({"turn_id":turn,"messages":[{"role":"user","content":"[CITY_1]"},{"role":"assistant","content":"","tool_calls":[{"id":"call_1","name":"fixture","arguments":"{}"}]},{"role":"tool","content":"{}","tool_call_id":"call_1"}],"source_seq":42,"dictionary_revision":7,"receipt":"opaque-synthetic","dictionary":{"[CITY_1]":"Synthetic"}})
}
async fn fixture(
    responses: Vec<(u16, Value)>,
) -> (String, tokio::task::JoinHandle<Vec<(String, Value)>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut captures = vec![];
        for (status, body) in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut bytes = vec![];
            let mut buf = [0; 4096];
            loop {
                let n = socket.read(&mut buf).await.unwrap();
                if n == 0 {
                    break;
                }
                bytes.extend_from_slice(&buf[..n]);
                if let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&bytes[..end]).to_ascii_lowercase();
                    let len = headers
                        .lines()
                        .find_map(|line| line.strip_prefix("content-length: "))
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or_default();
                    if bytes.len() >= end + 4 + len {
                        break;
                    }
                }
            }
            let end = bytes.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
            let headers = String::from_utf8_lossy(&bytes[..end]).into_owned();
            let posted = serde_json::from_slice(&bytes[end + 4..]).unwrap_or(Value::Null);
            captures.push((headers, posted));
            let data = if status == 204 {
                String::new()
            } else {
                body.to_string()
            };
            socket.write_all(format!("HTTP/1.1 {status} Fixture\r\nContent-Type: application/json\r\nX-Envai-Contract-Version: 3\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{data}",data.len()).as_bytes()).await.unwrap();
        }
        captures
    });
    (base, task)
}
fn params() -> Params {
    Params {
        path: [("chat_id".into(), CHAT.into())].into(),
        ..Params::default()
    }
}
fn capabilities() -> Value {
    json!({"protocol_version":3,"contract_version":3,"supported_contract_versions":[2,3],"legacy_v2_mode":"historical_reads_replay_only","features":["pii_anonymization","protected_client_context_v1","tool_pii_policy_v1"]})
}
#[tokio::test]
async fn protected_context_roundtrip_validates_turn_and_preserves_wire() {
    let old = snapshot(TURN);
    let (base, task) = fixture(vec![
        (200, capabilities()),
        (200, old.clone()),
        (200, capabilities()),
        (
            202,
            json!({"status":"accepted","anonymize":true,"turn_id":TURN}),
        ),
    ])
    .await;
    let client = Client::new(&base, Some("synthetic"), None).unwrap();
    let mut get = params();
    get.query.insert("turn_id".into(), vec![TURN.into()]);
    let result = client.recover_protected_context(get).await.unwrap();
    let input: ProtectedContextInput =
        serde_json::from_value(serde_json::to_value(result).unwrap()).unwrap();
    let mut post = params();
    post.headers
        .insert("Idempotency-Key".into(), "synthetic".into());
    let body:ChatMessageRequest=serde_json::from_value(json!({"message":"new","anonymize":true,"protected_context":serde_json::to_value(input).unwrap(),"resume_after_seq":47,"tool_pii_fields":{"fixture":{"input":["/query"]}}})).unwrap();
    client.send_chat_message(post, body).await.unwrap();
    let captures = task.await.unwrap();
    assert!(captures[1].0.contains("/protected-context?turn_id="));
    assert!(captures[1]
        .0
        .to_ascii_lowercase()
        .contains("cache-control: no-store"));
    assert_eq!(captures[3].1["protected_context"], old);
    assert!(captures[3].1.get("dictionary").is_none());
}
#[tokio::test]
async fn rejects_mismatched_snapshot_and_requires_idempotency() {
    let (base, task) = fixture(vec![
        (200, capabilities()),
        (200, snapshot("cmpl_00000000000000000000000000")),
    ])
    .await;
    let client = Client::new(&base, Some("synthetic"), None).unwrap();
    let mut get = params();
    get.query.insert("turn_id".into(), vec![TURN.into()]);
    assert!(client.recover_protected_context(get).await.is_err());
    assert_eq!(task.await.unwrap().len(), 2);
    let body: ChatMessageRequest = serde_json::from_value(
        json!({"message":"new","anonymize":true,"protected_context":snapshot(TURN)}),
    )
    .unwrap();
    assert!(client.send_chat_message(params(), body).await.is_err());
}
#[test]
fn typed_tool_policy_and_output_selection_are_independent() {
    let request:ProjectToolCreateRequest=serde_json::from_value(json!({"name":"fixture","parameters":{"type":"object"},"pii":{"input":{"/name":"required","/id":"none"},"output":{"/response":"optional"}}})).unwrap();
    assert_eq!(
        serde_json::to_value(request).unwrap()["pii"]["output"]["/response"],
        "optional"
    );
    assert!(serde_json::from_value::<ProjectToolCreateRequest>(json!({"name":"fixture","parameters":{"type":"object"},"pii":{"output":{"/response":"never"}}})).is_err());
    let with = ToolOutputRequest {
        call_id: "tc_1".into(),
        output: "{}".into(),
        is_error: None,
        pii_fields: Some(vec!["/response".into()]),
    };
    let without = ToolOutputRequest {
        call_id: "tc_2".into(),
        output: "{}".into(),
        is_error: None,
        pii_fields: None,
    };
    assert_eq!(
        serde_json::to_value(with).unwrap()["pii_fields"],
        json!(["/response"])
    );
    assert!(serde_json::to_value(without)
        .unwrap()
        .get("pii_fields")
        .is_none());
}

#[tokio::test]
async fn protected_context_error_codes_are_endpoint_and_status_scoped() {
    for (get, status, wire, expected) in [
        (
            true,
            409,
            "protected_context_unavailable",
            "protected_context_unavailable",
        ),
        (
            true,
            503,
            "protected_context_unavailable",
            "protected_context_unavailable",
        ),
        (
            false,
            422,
            "invalid_protected_context",
            "invalid_protected_context",
        ),
        (
            false,
            409,
            "protected_context_conflict",
            "protected_context_conflict",
        ),
        (true, 409, "synthetic_private_value", "http_error"),
        (false, 409, "synthetic_private_value", "http_error"),
        (false, 422, "protected_context_conflict", "http_error"),
        (true, 409, "protected_context_conflict", "http_error"),
        (true, 422, "protected_context_unavailable", "http_error"),
        (false, 409, "protected_context_unavailable", "http_error"),
    ] {
        let (base,task)=fixture(vec![(200,capabilities()),(status,json!({"error":{"type":"synthetic_private_value","code":wire,"message":"synthetic_private_value","details":{"secret":"synthetic_private_value"}}}))]).await;
        let client = Client::new(&base, Some("synthetic"), None).unwrap();
        let err = if get {
            let mut query = params();
            query.query.insert("turn_id".into(), vec![TURN.into()]);
            client.recover_protected_context(query).await.unwrap_err()
        } else {
            let mut post = params();
            post.headers
                .insert("Idempotency-Key".into(), "synthetic".into());
            let body: ChatMessageRequest = serde_json::from_value(
                json!({"message":"new","anonymize":true,"protected_context":snapshot(TURN)}),
            )
            .unwrap();
            client.send_chat_message(post, body).await.unwrap_err()
        };
        assert!(!format!("{err:?}").contains("synthetic_private_value"));
        match err {
            envai_teams_sdk::Error::Api {
                status: actual,
                code,
                error_type,
                request_id,
            } => {
                assert_eq!(actual, status);
                assert_eq!(code, expected);
                assert!(error_type.is_none() && request_id.is_none());
            }
            _ => panic!("expected sanitized API error"),
        }
        assert_eq!(task.await.unwrap().len(), 2);
    }
}

#[tokio::test]
async fn client_owned_exact_turn_requires_capability_key_and_matching_digest() {
    let body = json!({"message":"test","model":"vendor/model","client_turn_context":{"system_prompt":"prompt","tools":[{"name":"read","description":"fixture","parameters":{"type":"object","properties":{}},"timeout_seconds":600}]}});
    let digest = "860ce5a12365060413bc345b6287a08a831f8437707f917a9abdfc068eb2c2e2";
    for (mode, supported, with_key, receipt_digest) in [
        ("accepted", true, true, Some(digest)),
        ("missing capability", false, true, None),
        ("missing key", true, false, None),
        ("missing digest", true, true, None),
        (
            "mismatch",
            true,
            true,
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ),
    ] {
        let mut caps = capabilities();
        caps["features"] = if supported {
            json!(["client_turn_context_v1"])
        } else {
            json!([])
        };
        let mut responses = Vec::new();
        if with_key {
            responses.push((200, caps));
            if supported {
                let mut receipt = json!({"status":"accepted","turn_id":TURN});
                if let Some(value) = receipt_digest {
                    receipt["client_turn_context_digest"] = value.into();
                }
                responses.push((202, receipt));
            }
        }
        let (base, task) = fixture(responses).await;
        let client = Client::new(&base, Some("synthetic"), None).unwrap();
        let mut post = params();
        if with_key {
            post.headers
                .insert("Idempotency-Key".into(), "qa-key".into());
        }
        let request: ChatMessageWithModelRequest = serde_json::from_value(body.clone()).unwrap();
        let result = client.send_chat_message_with_model(post, request).await;
        if mode == "accepted" {
            assert_eq!(
                result.unwrap().client_turn_context_digest.as_deref(),
                Some(digest)
            );
        } else {
            assert!(result.is_err(), "{mode} must fail");
        }
        let captures = task.await.unwrap();
        if with_key && supported {
            assert_eq!(captures.len(), 2);
            let (headers, submitted) = &captures[1];
            assert!(headers.contains("/messages-with-model"));
            assert!(headers
                .to_ascii_lowercase()
                .contains("authorization: bearer synthetic"));
            assert!(headers
                .to_ascii_lowercase()
                .contains("idempotency-key: qa-key"));
            assert_eq!(*submitted, body);
        }
    }
}
