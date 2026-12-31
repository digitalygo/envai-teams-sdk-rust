use envai_teams_sdk::{
    BillingServiceClient, Client, Error, HumanSessionClient, InternalServiceClient, Operation,
    Params, Payload, PublicCallbackClient,
};
use ring::hmac;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

const BILLING_SECRET: &[u8] = b"synthetic-only-billing-secret-32-bytes";
#[derive(Debug)]
struct Request {
    line: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}
struct Reply {
    status: u16,
    body: Vec<u8>,
    media: &'static str,
    extra: &'static str,
}
fn reply(status: u16, body: Value) -> Reply {
    Reply {
        status,
        body: if status == 204 {
            vec![]
        } else {
            serde_json::to_vec(&body).unwrap()
        },
        media: "application/json",
        extra: "",
    }
}
fn csrf_response() -> Reply {
    Reply {
        extra: "Set-Cookie: session=fixture-session; Path=/; HttpOnly\r\n",
        ..reply(200, json!({"data":{"csrf_token":"fixture-csrf-token"}}))
    }
}
async fn wire(replies: Vec<Reply>) -> (String, tokio::task::JoinHandle<Vec<Request>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let capture = tokio::spawn(async move {
        let mut result = Vec::new();
        for r in replies {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buf = Vec::new();
            let (end, headers) = loop {
                let mut piece = [0; 4096];
                let n = socket.read(&mut piece).await.unwrap();
                assert!(n > 0);
                buf.extend_from_slice(&piece[..n]);
                if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..end]);
                    let headers: BTreeMap<String, String> = head
                        .lines()
                        .skip(1)
                        .filter_map(|line| line.split_once(':'))
                        .map(|(k, v)| (k.to_ascii_lowercase(), v.trim().to_owned()))
                        .collect();
                    let len = headers
                        .get("content-length")
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(0);
                    if buf.len() >= end + 4 + len {
                        break (end, headers);
                    }
                }
            };
            let line = String::from_utf8_lossy(&buf[..end])
                .lines()
                .next()
                .unwrap()
                .to_owned();
            let body = buf[end + 4..].to_vec();
            let head=format!("HTTP/1.1 {} Fixture\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n{}\r\n",r.status,r.media,r.body.len(),r.extra);
            socket.write_all(head.as_bytes()).await.unwrap();
            socket.write_all(&r.body).await.unwrap();
            result.push(Request {
                line,
                headers,
                body,
            });
        }
        result
    });
    (base, capture)
}
fn fixture_params(case: &Value) -> Params {
    Params {
        path: serde_json::from_value(case["params"]["path"].clone()).unwrap(),
        query: serde_json::from_value(case["params"]["query"].clone()).unwrap(),
        headers: serde_json::from_value(case["params"]["headers"].clone()).unwrap(),
    }
}
fn raw_fixture(case: &Value) -> Vec<u8> {
    if case["id"] == "receiveElevenLabsCallback" {
        vec![0, 255, 1, 2]
    } else {
        b" { \"fixture\" : true }\n".to_vec()
    }
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
include!("fixtures/scoped_calls.rs");

#[test]
fn full_inventory_matches_pinned_openapi() {
    let openapi: Value =
        serde_json::from_str(include_str!("../contracts/openapi-effective.json")).unwrap();
    let expected: BTreeSet<_> = openapi["paths"]
        .as_object()
        .unwrap()
        .values()
        .flat_map(|p| p.as_object().unwrap().values())
        .filter_map(|d| d["operationId"].as_str())
        .collect();
    let actual: BTreeSet<_> = Operation::ALL.iter().map(|op| op.id()).collect();
    assert_eq!(expected.len(), 151);
    assert_eq!(actual, expected);
    assert_eq!(Operation::PROJECT_INVENTORY.len(), 94);
}
#[tokio::test]
async fn scoped_typed_methods_match_pinned_wire_and_credential_boundaries() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/scoped-http.json")).unwrap();
    assert_eq!(cases.len(), 113);
    let mut failures = Vec::new();
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let scope = case["scope"].as_str().unwrap();
        let prep = scope == "human" && id != "getAuthCsrf";
        let status = case["status"].as_u64().unwrap() as u16;
        let mut actual = if case["kind"] == "binary" {
            Reply {
                status,
                body: b"fixture-data".to_vec(),
                media: "application/octet-stream",
                extra: "",
            }
        } else {
            reply(status, case["response"].clone())
        };
        if id == "getAuthCsrf" {
            actual = csrf_response()
        }
        let mut replies = Vec::new();
        if prep {
            replies.push(csrf_response())
        }
        replies.push(actual);
        let (base, capture) = wire(replies).await;
        let human = HumanSessionClient::new(&base).unwrap();
        let public = PublicCallbackClient::new(&base).unwrap();
        let internal = InternalServiceClient::new(&base, "fixture-internal-token").unwrap();
        let billing = BillingServiceClient::new(&base, BILLING_SECRET).unwrap();
        if prep {
            human.get_auth_csrf(Params::default()).await.unwrap();
        }
        let result = invoke(&case, &human, &public, &internal, &billing).await;
        if let Err(e) = result {
            failures.push(format!("{id}: {e:?}"));
            capture.abort();
            continue;
        }
        let requests = capture.await.unwrap();
        let req = requests.last().unwrap();
        let request_path = req.line.split_whitespace().nth(1).unwrap();
        assert_eq!(
            req.line.split_whitespace().next().unwrap(),
            case["method"].as_str().unwrap(),
            "{id}"
        );
        assert_eq!(
            request_path.split('?').next().unwrap(),
            case["path"].as_str().unwrap(),
            "{id}"
        );
        let wire_url = url::Url::parse(&format!("http://127.0.0.1{request_path}")).unwrap();
        let mut wire_query: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (k, v) in wire_url.query_pairs() {
            wire_query
                .entry(k.into_owned())
                .or_default()
                .push(v.into_owned());
        }
        assert_eq!(wire_query, fixture_params(&case).query, "{id}");
        for (name, value) in fixture_params(&case).headers {
            assert_eq!(
                req.headers.get(&name.to_ascii_lowercase()),
                Some(&value),
                "{id} {name}"
            );
        }
        if case["body_kind"] == "json" && case["raw"] != true {
            assert_eq!(
                serde_json::from_slice::<Value>(&req.body).unwrap(),
                case["body"],
                "{id}"
            );
        }
        if case["body_kind"] == "multipart" {
            assert!(
                req.headers["content-type"].starts_with("multipart/form-data; boundary="),
                "{id}"
            );
        }
        match scope {
            "human" => {
                assert!(!req.headers.contains_key("authorization"), "{id}");
                if prep {
                    assert_eq!(
                        req.headers.get("cookie").map(String::as_str),
                        Some("session=fixture-session"),
                        "{id}"
                    );
                }
                if case["method"] != "GET" {
                    assert_eq!(
                        req.headers.get("x-csrf-token").map(String::as_str),
                        Some("fixture-csrf-token"),
                        "{id}"
                    );
                }
            }
            "public" => {
                assert!(
                    !req.headers.contains_key("authorization")
                        && !req.headers.contains_key("cookie")
                        && !req.headers.contains_key("x-csrf-token"),
                    "{id}"
                );
            }
            "internal" => {
                assert_eq!(
                    req.headers.get("authorization").map(String::as_str),
                    Some("Bearer fixture-internal-token"),
                    "{id}"
                );
                assert!(!req.headers.contains_key("cookie"), "{id}");
            }
            "billing" => {
                assert!(
                    !req.headers.contains_key("authorization")
                        && !req.headers.contains_key("cookie"),
                    "{id}"
                );
                assert!(
                    request_path.starts_with("/internal/v1/billing/")
                        && !request_path.contains('?'),
                    "{id}"
                );
                let audience = &req.headers["x-envai-billing-audience"];
                let timestamp = &req.headers["x-envai-billing-timestamp"];
                let nonce = &req.headers["x-envai-billing-nonce"];
                assert_eq!(audience, "envai-billing");
                assert_eq!(nonce.len(), 32);
                let canonical = format!(
                    "{audience}\n{timestamp}\n{nonce}\n{}\n{request_path}\n{}",
                    case["method"].as_str().unwrap(),
                    hex(&Sha256::digest(&req.body))
                );
                let expected = hex(hmac::sign(
                    &hmac::Key::new(hmac::HMAC_SHA256, BILLING_SECRET),
                    canonical.as_bytes(),
                )
                .as_ref());
                assert_eq!(req.headers["x-envai-billing-signature"], expected, "{id}");
            }
            _ => panic!("invalid fixture scope"),
        }
        if case["raw"] == true {
            assert_eq!(req.body, raw_fixture(&case), "{id}");
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
#[tokio::test]
async fn scope_wrong_credentials_fail_closed() {
    let dead = "http://127.0.0.1:1/api/v1";
    assert!(HumanSessionClient::new("http://example.invalid").is_err());
    assert!(PublicCallbackClient::new("http://example.invalid").is_err());
    assert!(InternalServiceClient::new("http://control-plane", "fixture-service").is_err());
    assert!(InternalServiceClient::new_trusted_private_http(
        "http://control-plane",
        "fixture-service"
    )
    .is_ok());
    assert!(InternalServiceClient::new(dead, "envai_sk_fixture").is_err());
    assert!(BillingServiceClient::new(dead, b"short").is_err());
    assert!(
        BillingServiceClient::new_trusted_private_http("http://control-plane", BILLING_SECRET)
            .is_ok()
    );
    let project = Client::new(dead, Some("fixture-project"), None).unwrap();
    for op in [
        Operation::GetCompany,
        Operation::InternalWikiDispatch,
        Operation::ReserveBilling,
        Operation::Login,
        Operation::CreateApiKey,
    ] {
        assert!(matches!(
            project
                .json::<Value>(op, Params::default(), Payload::None)
                .await,
            Err(Error::Unsupported(_))
        ));
    }
    let human = HumanSessionClient::new(dead).unwrap();
    assert!(matches!(human.create_image_generation(Params::default(), serde_json::from_value(json!({"model":"fixture","prompt":"fixture","webhook_url":"https://example.invalid/callback"})).unwrap()).await, Err(Error::Unsupported(_))));
    assert!(matches!(
        human
            .login(
                Params::default(),
                serde_json::from_value(json!({"email":"a@example.test","password":"fixture"}))
                    .unwrap()
            )
            .await,
        Err(Error::Config(_))
    ));
    assert!(matches!(
        human
            .upload_image(Params::default(), envai_teams_sdk::multipart::Form::new())
            .await,
        Err(Error::Unsupported(_))
    ));
}

#[tokio::test]
async fn human_password_lifecycle_rotates_cookie_and_rejects_stale_csrf_even_when_uncertain() {
    let user = json!({"data":{"id":"fixture","name":"Fixture","email":"a@example.test","email_verified":false,"email_verified_at":null,"is_super_admin":false}});
    let mut login_reply = reply(200, user);
    login_reply.extra="Set-Cookie: session=rotated; Path=/; HttpOnly\r\nSet-Cookie: foreign=blocked; Domain=example.invalid; Path=/\r\nSet-Cookie: limited=auth; Path=/api/v1/auth\r\nSet-Cookie: expired=gone; Max-Age=0; Path=/\r\n";
    let csrf2 = Reply {
        extra: "",
        ..reply(200, json!({"data":{"csrf_token":"fresh-token"}}))
    };
    let (base, capture) = wire(vec![
        csrf_response(),
        login_reply,
        csrf2,
        reply(204, Value::Null),
    ])
    .await;
    let human = HumanSessionClient::new(&base).unwrap();
    human.get_auth_csrf(Params::default()).await.unwrap();
    human
        .login(
            Params::default(),
            serde_json::from_value(json!({"email":"a@example.test","password":"fixture-password"}))
                .unwrap(),
        )
        .await
        .unwrap();
    assert!(matches!(
        human.logout(Params::default()).await,
        Err(Error::Config(_))
    ));
    human.get_auth_csrf(Params::default()).await.unwrap();
    human.logout(Params::default()).await.unwrap();
    let req = capture.await.unwrap();
    assert_eq!(req.len(), 4);
    assert!(!req[0].headers.contains_key("cookie"));
    assert_eq!(req[1].headers["cookie"], "session=fixture-session");
    assert_eq!(req[1].headers["x-csrf-token"], "fixture-csrf-token");
    assert!(req[2].headers["cookie"].contains("session=rotated"));
    assert!(req[2].headers["cookie"].contains("limited=auth"));
    assert!(!req[2].headers["cookie"].contains("foreign="));
    assert!(!req[2].headers["cookie"].contains("expired="));
    assert_eq!(req[3].headers["x-csrf-token"], "fresh-token");
    assert!(req.iter().all(|r| !r.headers.contains_key("authorization")));
    assert!(matches!(
        human.logout(Params::default()).await,
        Err(Error::Config(_))
    ));
    let (base, capture) = wire(vec![
        csrf_response(),
        reply(503, json!({"error":{"code":"fixture_unavailable"}})),
    ])
    .await;
    let human = HumanSessionClient::new(&base).unwrap();
    human.get_auth_csrf(Params::default()).await.unwrap();
    assert!(matches!(
        human
            .login(
                Params::default(),
                serde_json::from_value(
                    json!({"email":"a@example.test","password":"fixture-password"})
                )
                .unwrap()
            )
            .await,
        Err(Error::Api { status: 503, .. })
    ));
    assert!(matches!(
        human.logout(Params::default()).await,
        Err(Error::Config(_))
    ));
    assert_eq!(capture.await.unwrap().len(), 2);
}

#[tokio::test]
async fn scoped_signatures_and_redirects_never_fallback_or_accept_forged_credentials() {
    let dead = "http://127.0.0.1:1/api/v1";
    let public = PublicCallbackClient::new(dead).unwrap();
    assert!(matches!(
        public
            .receive_stripe_billing_webhook(Params::default(), b"{} ".to_vec())
            .await,
        Err(Error::Parameter(_))
    ));
    assert!(matches!(
        public
            .receive_eleven_labs_callback(Params::default(), vec![1, 2])
            .await,
        Err(Error::Parameter(_))
    ));
    let mut forged = Params::default();
    forged
        .headers
        .insert("Authorization".into(), "Bearer fixture".into());
    assert!(matches!(
        public.health_check(forged).await,
        Err(Error::Parameter(_))
    ));
    let billing = BillingServiceClient::new(dead, BILLING_SECRET).unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/scoped-http.json")).unwrap();
    let reserve = cases.iter().find(|c| c["id"] == "reserveBilling").unwrap();
    let mut params = fixture_params(reserve);
    params.query.insert("unexpected".into(), vec!["x".into()]);
    assert!(matches!(
        billing
            .reserve_billing(
                params,
                serde_json::from_value(reserve["body"].clone()).unwrap()
            )
            .await,
        Err(Error::Parameter(_))
    ));
    let mut params = fixture_params(reserve);
    params
        .headers
        .insert("X-Envai-Billing-Signature".into(), "forged".into());
    assert!(matches!(
        billing
            .reserve_billing(
                params,
                serde_json::from_value(reserve["body"].clone()).unwrap()
            )
            .await,
        Err(Error::Parameter(_))
    ));
    let r = Reply {
        extra: "Location: http://127.0.0.1:1/foreign\r\n",
        ..reply(302, Value::Null)
    };
    let (base, capture) = wire(vec![r]).await;
    let public = PublicCallbackClient::new(&base).unwrap();
    assert!(matches!(
        public.health_check(Params::default()).await,
        Err(Error::Api { status: 302, .. })
    ));
    assert_eq!(capture.await.unwrap().len(), 1);
}

#[tokio::test]
async fn newly_exposed_response_contract_rejects_bad_schema_media_and_status() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/scoped-http.json")).unwrap();
    let company = cases.iter().find(|c| c["id"] == "getCompany").unwrap();
    for response in [
        reply(200, json!({"data":{"id":17}})),
        Reply {
            media: "text/plain",
            ..reply(200, company["response"].clone())
        },
        reply(201, company["response"].clone()),
    ] {
        let (base, capture) = wire(vec![csrf_response(), response]).await;
        let human = HumanSessionClient::new(&base).unwrap();
        human.get_auth_csrf(Params::default()).await.unwrap();
        assert!(matches!(
            human.get_company(fixture_params(company)).await,
            Err(Error::Protocol(_))
        ));
        assert_eq!(capture.await.unwrap().len(), 2);
    }
}

#[tokio::test]
async fn newly_exposed_nullable_overloads_preserve_explicit_null_and_omission() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/scoped-http.json")).unwrap();
    let cases: Vec<_> = cases
        .iter()
        .filter(|c| !c["null_fields"].as_array().unwrap().is_empty())
        .collect();
    assert_eq!(cases.len(), 7);
    for case in cases {
        let id = case["id"].as_str().unwrap();
        let prep = case["scope"] == "human";
        let status = case["status"].as_u64().unwrap() as u16;
        let mut replies = Vec::new();
        if prep {
            replies.push(csrf_response())
        }
        replies.push(reply(status, case["response"].clone()));
        replies.push(reply(status, case["response"].clone()));
        let (base, capture) = wire(replies).await;
        let human = HumanSessionClient::new(&base).unwrap();
        let public = PublicCallbackClient::new(&base).unwrap();
        let internal = InternalServiceClient::new(&base, "fixture-internal-token").unwrap();
        let billing = BillingServiceClient::new(&base, BILLING_SECRET).unwrap();
        if prep {
            human.get_auth_csrf(Params::default()).await.unwrap();
        }
        invoke(case, &human, &public, &internal, &billing)
            .await
            .unwrap_or_else(|e| panic!("{id} omission {e:?}"));
        invoke_nulls(case, &human, &billing)
            .await
            .unwrap_or_else(|e| panic!("{id} explicit null {e:?}"));
        let requests = capture.await.unwrap();
        let absent = &requests[requests.len() - 2];
        let explicit = requests.last().unwrap();
        let absent_body: Value = serde_json::from_slice(&absent.body).unwrap();
        let explicit_body: Value = serde_json::from_slice(&explicit.body).unwrap();
        let mut expected = absent_body.clone();
        let object = expected.as_object_mut().unwrap();
        for field in case["null_fields"].as_array().unwrap() {
            let field = field.as_str().unwrap();
            assert!(!object.contains_key(field), "{id} {field}");
            object.insert(field.into(), Value::Null);
        }
        assert_eq!(explicit_body, expected, "{id}");
        if case["scope"] == "billing" {
            let path = explicit.line.split_whitespace().nth(1).unwrap();
            let canonical = format!(
                "{}\n{}\n{}\n{}\n{path}\n{}",
                explicit.headers["x-envai-billing-audience"],
                explicit.headers["x-envai-billing-timestamp"],
                explicit.headers["x-envai-billing-nonce"],
                case["method"].as_str().unwrap(),
                hex(&Sha256::digest(&explicit.body))
            );
            assert_eq!(
                explicit.headers["x-envai-billing-signature"],
                hex(hmac::sign(
                    &hmac::Key::new(hmac::HMAC_SHA256, BILLING_SECRET),
                    canonical.as_bytes()
                )
                .as_ref()),
                "{id}"
            );
        }
    }
    let human = HumanSessionClient::new("http://127.0.0.1:1").unwrap();
    let body = serde_json::from_value(json!({"name":"fixture","description":"value"})).unwrap();
    assert!(matches!(
        human
            .create_project_with_nulls(
                Params::default(),
                body,
                &[envai_teams_sdk::CreateProjectNullField::Description]
            )
            .await,
        Err(Error::Parameter(_))
    ));
}
