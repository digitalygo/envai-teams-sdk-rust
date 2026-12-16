use std::time::Duration;

use envai_teams_sdk::{
    models::TeamDelegationReceipt,
    waiters::{DelegatedJobIdentity, PollOptions, WaitError},
    Client,
};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

const CHAT: &str = "cht_01j5abcdefghjkmnpqrstvwxyz";
const TURN: &str = "cmpl_01j5abcdefghjkmnpqrstvwxyz";
const TASK: &str = "tsk_01j5abcdefghjkmnpqrstvwxyz";

fn capabilities(feature: &str) -> Value {
    json!({
        "protocol_version":3,"contract_version":3,"families":[],"event_types":[],
        "tool_kinds":[],"features":[feature],"supported_contract_versions":[2,3],
        "legacy_v2_mode":"historical_reads_replay_only"
    })
}

async fn fixture(responses: Vec<Value>) -> (Client, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let capture = tokio::spawn(async move {
        let mut requests = Vec::new();
        for response in responses {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut piece = [0; 1024];
                let n = socket.read(&mut piece).await.unwrap();
                assert!(n > 0);
                request.extend_from_slice(&piece[..n]);
                assert!(request.len() < 32 * 1024);
            }
            requests.push(String::from_utf8(request).unwrap());
            let data = response.to_string();
            let output = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nX-Envai-Contract-Version: 3\r\nX-Envai-Extensions: native-tasks-v1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                data.len(), data
            );
            socket.write_all(output.as_bytes()).await.unwrap();
        }
        requests
    });
    let client = Client::new(&base, Some("synthetic-key"), None).unwrap();
    (client, capture)
}

fn options() -> PollOptions {
    PollOptions {
        interval: Duration::from_millis(5),
        timeout: Duration::from_secs(3),
    }
}

#[tokio::test]
async fn independent_waits_with_only_its_capability_and_no_mutations() {
    let (client, capture) = fixture(vec![
        capabilities("independent_jobs"),
        json!({"task_id":TASK,"target_chat_id":CHAT,"origin_turn_id":"","status":"running"}),
        json!({"task_id":TASK,"target_chat_id":CHAT,"origin_turn_id":"","status":"completed"}),
    ])
    .await;
    let terminal = client
        .wait_independent_job(CHAT, TASK, options())
        .await
        .unwrap();
    assert_eq!(terminal.status, "completed");
    let requests = capture.await.unwrap();
    assert!(requests[0].starts_with("GET /api/v1/atp/v3/capabilities "));
    let task_path = format!("GET /api/v1/atp/v3/chats/{CHAT}/tasks/{TASK} ");
    assert!(requests[1..]
        .iter()
        .all(|request| request.starts_with(&task_path)));
}

#[tokio::test]
async fn mismatched_independent_response_fails_without_followup() {
    let (client, capture) = fixture(vec![
        capabilities("independent_jobs"),
        json!({"task_id":TASK,"target_chat_id":CHAT,"origin_turn_id":TURN,"status":"completed"}),
    ])
    .await;
    assert!(matches!(
        client.wait_independent_job(CHAT, TASK, options()).await,
        Err(WaitError::Protocol(_))
    ));
    assert_eq!(capture.await.unwrap().len(), 2);
}

#[tokio::test]
async fn admitted_delegation_accepts_omitted_target_but_requires_origin() {
    let (client, capture) = fixture(vec![
        capabilities("delegated_job_lifecycle"),
        json!({"task_id":TASK,"origin_turn_id":TURN,"status":"completed"}),
    ])
    .await;
    let receipt = TeamDelegationReceipt {
        task_id: TASK.into(),
        target_chat_id: CHAT.into(),
        turn_id: TURN.into(),
    };
    let terminal = client
        .resume_delegated_job(
            CHAT,
            TASK,
            DelegatedJobIdentity {
                receipt: &receipt,
                request: None,
            },
            options(),
        )
        .await
        .unwrap();
    assert_eq!(terminal.origin_turn_id, TURN);
    assert_eq!(capture.await.unwrap().len(), 2);
}
