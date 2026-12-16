use envai_teams_sdk::{
    background::{
        BackgroundError, BackgroundFailure, BackgroundOptions, BackgroundToolFuture,
        LiveToolRequest,
    },
    models::TeamDelegationRequest,
    waiters::PollOptions,
    Client,
};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};

const TARGET: &str = "cht_01ARZ3NDEKTSV4RRFFQ69G5FAV";
const ORIGIN: &str = "cht_01ARZ3NDEKTSV4RRFFQ69G5FAW";
const TURN: &str = "cmpl_01ARZ3NDEKTSV4RRFFQ69G5FAV";
const OLD: &str = "cmpl_01ARZ3NDEKTSV4RRFFQ69G5FAX";

#[derive(Default)]
struct Execution {
    live_sent: AtomicBool,
    premature: AtomicBool,
    posts: AtomicUsize,
    callbacks: AtomicUsize,
    forbidden: AtomicUsize,
}

async fn frame(socket: &mut TcpStream, data: Value) {
    socket
        .write_all(format!("data: {data}\n\n").as_bytes())
        .await
        .unwrap();
}

fn evt(seq: i64, turn: Option<&str>, kind: &str, data: Value, agent: Value) -> Value {
    json!({
        "v":3, "id":"evt_01ARZ3NDEKTSV4RRFFQ69G5FA0", "seq":seq,
        "ts":"2026-10-12T22:00:00Z", "chat_id":TARGET, "turn_id":turn,
        "agent":agent,"type":kind,"data":data
    })
}

fn tool() -> Value {
    json!({"kind":"client", "call_id":"tc_01ARZ3NDEKTSV4RRFFQ69G5FA0", "tool_name":"fixture_echo", "args":{},
        "signature":{"alg":"EdDSA", "kid":"sdk-fixture-only", "sig":"DSTOmYxNwtR0cGmunXNdQNMV-7fjsXK4gZdjM5zmN4xoMR3wtgC286xo2rkGSApw5yTvDUfHuzJRyRZLdu3yAw"}})
}

fn agent() -> Value {
    json!({"instance_id":"ag_01ARZ3NDEKTSV4RRFFQ69G5FAV","name":"orchestrator","role":"orchestrator","parent_id":null})
}

async fn read_head(socket: &mut TcpStream) -> String {
    let mut buffer = Vec::new();
    while !buffer.windows(4).any(|p| p == b"\r\n\r\n") {
        let mut chunk = [0; 1024];
        let count = socket.read(&mut chunk).await.unwrap();
        assert_ne!(count, 0);
        buffer.extend_from_slice(&chunk[..count]);
        assert!(buffer.len() < 32_768);
    }
    let split = buffer.windows(4).position(|p| p == b"\r\n\r\n").unwrap() + 4;
    let head = String::from_utf8_lossy(&buffer[..split]).into_owned();
    let expected = head
        .lines()
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse::<usize>().unwrap())
        })
        .unwrap_or(0);
    while buffer.len() - split < expected {
        let mut chunk = [0; 1024];
        let count = socket.read(&mut chunk).await.unwrap();
        assert_ne!(count, 0);
        buffer.extend_from_slice(&chunk[..count]);
        assert!(buffer.len() < 32_768);
    }
    head
}

async fn reply(socket: &mut TcpStream, code: u16, body: Value) {
    let body = body.to_string();
    socket.write_all(format!("HTTP/1.1 {code} Fixture\r\nX-Envai-Contract-Version: 3\r\nX-Envai-Extensions: native-tasks-v1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
}

async fn serve(mut socket: TcpStream, execution: Arc<Execution>, gap: bool, wrong_target: bool) {
    let req = read_head(&mut socket).await;
    let path = req.split_ascii_whitespace().nth(1).unwrap();
    if path.ends_with("/capabilities") {
        assert!(req
            .to_ascii_lowercase()
            .contains("x-envai-extensions: native-tasks-v1"));
        reply(&mut socket,200,json!({"protocol_version":3,"contract_version":3,"supported_contract_versions":[2,3],"legacy_v2_mode":"historical_reads_replay_only","families":[],"event_types":[],"tool_kinds":[],"features":["detached_background","cross_team_delegation","delegated_job_lifecycle","delegation_notify_origin"]})).await;
    } else if path.ends_with("/events") {
        assert!(path.contains(TARGET));
        socket.write_all(b"HTTP/1.1 200 OK\r\nX-Envai-Contract-Version: 3\r\nX-Envai-Extensions: native-tasks-v1\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n").await.unwrap();
        frame(
            &mut socket,
            evt(
                if gap { 2 } else { 1 },
                Some(OLD),
                "agent.tool.request",
                tool(),
                agent(),
            ),
        )
        .await;
        if gap {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        execution.live_sent.store(true, Ordering::SeqCst);
        frame(&mut socket, evt(0, None, "ping", json!({}), Value::Null)).await;
        for _ in 0..100 {
            if execution.posts.load(Ordering::SeqCst) != 0 {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        if !wrong_target {
            frame(&mut socket,evt(2,None,"task.event",json!({"task_id":"child","origin_turn_id":TURN,"event_type":"agent.tool.request","event_payload":tool()}),agent())).await;
        }
        tokio::time::sleep(Duration::from_millis(180)).await;
    } else if path.ends_with("/delegations") {
        assert!(path.contains(ORIGIN));
        if !execution.live_sent.load(Ordering::SeqCst) {
            execution.premature.store(true, Ordering::SeqCst);
        }
        execution.posts.fetch_add(1, Ordering::SeqCst);
        reply(&mut socket,202,json!({"task_id":"job","turn_id":TURN,"target_chat_id":if wrong_target { ORIGIN } else { TARGET }})).await;
    } else if path.ends_with("/tasks/job") && path.contains(ORIGIN) {
        let complete = execution.callbacks.load(Ordering::SeqCst) != 0;
        reply(&mut socket,200,json!({"task_id":"job","origin_turn_id":"original-origin","target_chat_id":TARGET,"status":if complete {"completed"} else {"running"},"output":"only final origin snapshot"})).await;
    } else {
        execution.forbidden.fetch_add(1, Ordering::SeqCst);
        reply(&mut socket, 404, json!({})).await;
    }
}

async fn start(
    gap: bool,
    wrong_target: bool,
) -> (Client, Arc<Execution>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let execution = Arc::new(Execution::default());
    let state = execution.clone();
    let server = tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            tokio::spawn(serve(socket, state.clone(), gap, wrong_target));
        }
    });
    (
        Client::new(&base, Some("loopback-test-only"), None).unwrap(),
        execution,
        server,
    )
}

fn options() -> BackgroundOptions {
    BackgroundOptions {
        after: 0,
        live_timeout: Duration::from_secs(2),
        poll: PollOptions {
            interval: Duration::from_millis(20),
            timeout: Duration::from_secs(3),
        },
    }
}

fn request() -> TeamDelegationRequest {
    TeamDelegationRequest {
        workspace_id: "fixture".into(),
        event_id: "fixture-event".into(),
        origin_turn_id: "original-origin".into(),
        target_chat_id: TARGET.into(),
        prompt: "fixture only".into(),
        notify_origin: Some(false),
        strict_model: None,
    }
}

#[tokio::test]
async fn subscribes_before_one_admission_and_delivers_only_live_correlated_metadata() {
    let (client, state, server) = start(false, false).await;
    let state_for_callback = state.clone();
    let mock_metadata_callback = move |request: LiveToolRequest| -> BackgroundToolFuture {
        let state = state_for_callback.clone();
        Box::pin(async move {
            assert_eq!(request.turn_id(), TURN);
            assert_eq!(request.chat_id(), TARGET);
            assert_eq!(request.task_id(), Some("child"));
            assert_eq!(request.envelope()["data"], tool());
            state.callbacks.fetch_add(1, Ordering::SeqCst);
            Ok(())
        })
    };
    let task = client
        .run_delegated_job(ORIGIN, request(), options(), Some(&mock_metadata_callback))
        .await
        .unwrap();
    assert_eq!(task.status, "completed");
    assert_eq!(task.output.as_deref(), Some("only final origin snapshot"));
    assert_eq!(state.posts.load(Ordering::SeqCst), 1);
    assert_eq!(state.callbacks.load(Ordering::SeqCst), 1);
    assert_eq!(state.forbidden.load(Ordering::SeqCst), 0);
    assert!(!state.premature.load(Ordering::SeqCst));
    server.abort();
}

#[tokio::test]
async fn replay_gap_fails_before_admission() {
    let (client, state, server) = start(true, false).await;
    assert!(matches!(
        client
            .run_delegated_job(ORIGIN, request(), options(), None)
            .await,
        Err(BackgroundError::BeforeAdmission(BackgroundFailure::Gap {
            expected: 1,
            received: 2
        }))
    ));
    assert_eq!(state.posts.load(Ordering::SeqCst), 0);
    server.abort();
}

#[tokio::test]
async fn mismatched_target_after_admission_is_unknown_and_never_resent_or_cancelled() {
    let (client, state, server) = start(false, true).await;
    let result = client
        .run_delegated_job(ORIGIN, request(), options(), None)
        .await;
    assert!(matches!(
        result,
        Err(BackgroundError::Unknown {
            receipt: Some(_),
            cause: BackgroundFailure::Protocol(_)
        })
    ));
    assert_eq!(state.posts.load(Ordering::SeqCst), 1);
    assert_eq!(state.forbidden.load(Ordering::SeqCst), 0);
    server.abort();
}
