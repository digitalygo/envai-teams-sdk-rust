# Envai Teams Rust SDK

Asynchronous Rust client for the published Envai Teams project API. This branch is a pre-release and the SDK is not on crates.io.

The public contract comes from the same SDK release family as Go and TypeScript v1.0.0-alpha.8, Python v1.0.0-alpha.9, and PHP v1.10.0. The SDK exposes the 93-operation catalog, including the three session-only API-key operations that project clients intentionally reject locally.

## Included

- Generated HTTP methods and models for the public contract, JSON and multipart requests, streaming downloads, and bounded ATP v2/v3 event decoding with typed payloads.
- Protected chat messages and dictionary recovery, typed attachment mode and waiter, strict image lookup, Wiki operations and signed webhooks.
- Independent/delegated job, native background replay reconciliation, Wiki and image waiters, and pagination helpers. Optional bounded retries are limited to read-only JSON GETs.
- Signed application-provided client tools with in-memory and restart-safe file receipts. Optional PostgreSQL receipts use a dedicated Rust schema.
- Definition tooling CLI, reconciliation and file-backed state. The optional `tooling-sql` feature adds definition state for SQLite, PostgreSQL and MySQL. SQL schemas are explicit; the SDK does not apply migrations automatically.

## Start a chat turn

Supply the Envai Teams URL and a project API key. Keep API keys outside source code. The API path defaults to `/api/v1` for a bare origin; HTTPS is required outside loopback.

```rust,no_run
use envai_teams_sdk::{models::ChatMessageRequest, Client, Params};

async fn send(base: &str, api_key: &str, chat_id: &str) -> Result<String, envai_teams_sdk::Error> {
    let client = Client::new(base, Some(api_key), None)?;
    let params = Params {
        path: [("chat_id".into(), chat_id.into())].into(),
        ..Params::default()
    };
    let body = ChatMessageRequest {
        message: "Hello".into(),
        attachment_ids: None,
        model: None,
        strict_model: None,
        anonymize: None,
        dictionary: None,
    };
    Ok(client.send_chat_message(params, body).await?.turn_id)
}
```

`Client::list_models` exposes `defaults.orchestrator` and `defaults.subagent` as `Option<String>`. An explicitly null default means the role has no configured default (`None`); both keys must be present in the response. A missing key or non-string, non-null value remains a decoding error.

Check the published operation manifest in `contracts/operations.json` for path, query and header names. Use `Client::stream_chat_events` for live chat output; valid unknown event types retain their payload, and a `task.event` retains its outer task identity. A timeout does not imply a failed or safe-to-repeat server mutation.

## Validate a checkout

```sh
python3 scripts/generate.py --check
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
```

The parity tests use the published synthetic fixtures and a local loopback server, not a Teams tenant or a model provider. The optional live PostgreSQL/MySQL tests require isolated, explicitly migrated test databases. Local fixture coverage does not substitute for production integration testing.
