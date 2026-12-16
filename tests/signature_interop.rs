use std::time::{Duration, UNIX_EPOCH};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use envai_teams_sdk::{
    signatures::ToolVerifier,
    wiki_webhooks::{wiki_signing_input, WikiWebhookEvent, WikiWebhookVerifier},
    Client,
};
use reqwest::header::HeaderMap;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn server() -> (Client, Ed25519KeyPair, tokio::task::JoinHandle<Vec<String>>) {
    let pair = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
    let body = json!({"keys":[{
        "kty":"OKP","crv":"Ed25519","x":URL_SAFE_NO_PAD.encode(pair.public_key().as_ref()),
        "kid":"fixture-key","use":"sig","alg":"EdDSA"
    }]})
    .to_string();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let io = tokio::spawn(async move {
        let mut requests = Vec::new();
        for _ in 0..2 {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut chunks = Vec::new();
            while !chunks.ends_with(b"\r\n\r\n") {
                let mut part = [0; 1024];
                let len = socket.read(&mut part).await.unwrap();
                assert!(len > 0);
                chunks.extend_from_slice(&part[..len]);
                assert!(chunks.len() < 32 * 1024);
            }
            requests.push(String::from_utf8(chunks).unwrap());
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(response.as_bytes()).await.unwrap();
        }
        requests
    });
    let client = Client::new(&base, Some("synthetic-key"), None).unwrap();
    (client, pair, io)
}

#[tokio::test]
async fn verifies_scoped_tool_and_wiki_webhook_using_separate_public_key_sets() {
    let (client, pair, requests) = server().await;
    let tool = ToolVerifier::new(client.clone(), Duration::from_secs(60));
    let payload = br#"{"a":"test","z":1}"#;
    let mut scoped = b"envai-teams:client-tool:scope:v1\nchat\nturn\ncall\nlookup\n".to_vec();
    scoped.extend(payload);
    let mut legacy = b"call\nlookup\n".to_vec();
    legacy.extend(payload);
    let mut event = json!({
        "v":3,"type":"agent.tool.request","chat_id":"chat","turn_id":"turn",
        "data":{"kind":"client","call_id":"call","tool_name":"lookup","args":{"z":1.0,"a":"test"},
            "signature":{"alg":"EdDSA","kid":"fixture-key","sig":URL_SAFE_NO_PAD.encode(pair.sign(&legacy)),
                "scoped":{"version":1,"kid":"fixture-key","sig":URL_SAFE_NO_PAD.encode(pair.sign(&scoped))}}}
    });
    let request = tool.verify_scoped(&event, "chat", "turn").await.unwrap();
    assert_eq!(request.tool_name, "lookup");
    tool.verify_legacy(&request).await.unwrap();
    assert!(tool.verify_scoped(&event, "other", "turn").await.is_err());
    event["data"]["signature"]["scoped"] = Value::Null;
    assert!(tool.verify_scoped(&event, "chat", "turn").await.is_err());

    let wiki = WikiWebhookVerifier::new(client, "workspace");
    let body = json!({
        "schema_version":"1","event_id":"evt","workspace_id":"workspace","operation_id":"operation",
        "event_type":"wiki.inbox.file.processed","occurred_at":"2026-12-16T00:00:00Z",
        "file_id":"file","source_revision":1,"canonical_raw_path":"raw/file","availability":"raw"
    })
    .to_string()
    .into_bytes();
    let timestamp = "1000";
    let signature = URL_SAFE_NO_PAD.encode(pair.sign(&wiki_signing_input(
        "fixture-key",
        "evt",
        timestamp,
        &body,
    )));
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("envai-webhook-id", "evt"),
        ("envai-webhook-key-id", "fixture-key"),
        ("envai-webhook-timestamp", timestamp),
        ("envai-webhook-signature", signature.as_str()),
    ] {
        headers.insert(name, value.parse().unwrap());
    }
    let now = UNIX_EPOCH + Duration::from_secs(1000);
    let event = wiki.verify_at("POST", &headers, &body, now).await.unwrap();
    assert_eq!(event.raw, body);
    assert!(matches!(event.event, WikiWebhookEvent::FileProcessed(_)));
    let mut changed = body;
    changed.push(b' ');
    assert!(wiki
        .verify_at("POST", &headers, &changed, now)
        .await
        .is_err());
    let requests = requests.await.unwrap();
    assert!(requests[0].starts_with("GET /.well-known/jwks.json "));
    assert!(requests[1].starts_with("GET /.well-known/wiki-webhook-jwks.json "));
    assert!(requests
        .iter()
        .all(|r| !r.to_ascii_lowercase().contains("authorization:")));
}
