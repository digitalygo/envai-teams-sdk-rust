use envai_teams_sdk::{Client, Error, Operation, Params, Payload, RetryPolicy};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn server(
    responses: Vec<(&'static str, &'static str)>,
) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut lines = Vec::new();
        for (code, body) in responses {
            let (mut client, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            let mut buf = [0; 4096];
            while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                let read = client.read(&mut buf).await.unwrap();
                if read == 0 {
                    break;
                }
                request.extend_from_slice(&buf[..read]);
            }
            lines.push(
                String::from_utf8_lossy(&request)
                    .lines()
                    .next()
                    .unwrap()
                    .into(),
            );
            let response = format!(
                "HTTP/1.1 {code} Fixture\r\nContent-Type: application/json\r\nRetry-After: 9999\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()
            );
            client.write_all(response.as_bytes()).await.unwrap();
        }
        lines
    });
    (base, task)
}

fn client(base: &str) -> Client {
    Client::new(base, Some("synthetic"), None)
        .unwrap()
        .with_read_retries(RetryPolicy {
            retries: 1,
            base_delay: Duration::from_millis(1),
            max_delay: Duration::from_millis(5),
        })
        .unwrap()
}

#[tokio::test]
async fn read_retry_is_opt_in_and_honors_bounded_retry_after() {
    let (base, captured) = server(vec![
        ("503", "{}"),
        ("200", "{\"data\":{\"id\":\"workspace\"}}"),
    ])
    .await;
    let params = Params {
        path: [("workspace_id".into(), "fixture".into())].into(),
        ..Params::default()
    };
    let value: Value = tokio::time::timeout(
        Duration::from_secs(2),
        client(&base).json(Operation::GetWorkspace, params, Payload::None),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(value["id"], "workspace");
    let captured = captured.await.unwrap();
    assert_eq!(captured.len(), 2);
    assert_eq!(captured[0], captured[1]);

    let (base, captured) = server(vec![("503", "{}")]).await;
    let default = Client::new(&base, Some("synthetic"), None).unwrap();
    let error = default
        .json::<Value>(Operation::ListWorkspaces, Params::default(), Payload::None)
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Api { status: 503, .. }));
    assert_eq!(captured.await.unwrap().len(), 1);
}

#[tokio::test]
async fn retries_never_repeat_an_uncertain_mutation_or_stream() {
    let (base, captured) = server(vec![("503", "{}")]).await;
    let params = Params {
        path: [("chat_id".into(), "fixture".into())].into(),
        ..Params::default()
    };
    let error = client(&base)
        .json::<Value>(
            Operation::SendChatMessage,
            params,
            Payload::Json(json!({"message":"test"})),
        )
        .await
        .unwrap_err();
    assert!(matches!(error, Error::Api { status: 503, .. }));
    assert_eq!(captured.await.unwrap().len(), 1);

    let (base, captured) = server(vec![("503", "{}")]).await;
    let params = Params {
        path: [("chat_id".into(), "fixture".into())].into(),
        ..Params::default()
    };
    let error = match client(&base)
        .events(Operation::StreamChatEvents, params)
        .await
    {
        Ok(_) => panic!("unexpected open stream"),
        Err(error) => error,
    };
    assert!(matches!(error, Error::Api { status: 503, .. }));
    assert_eq!(captured.await.unwrap().len(), 1);
}
