# Envai Teams Rust SDK

Asynchronous Rust client for the published Envai Teams project API. This source-only pre-release is version `0.1.0-alpha.2`; the SDK is not on crates.io.

The historical base contract comes from the same reviewed SDK release family as Go and TypeScript v1.0.0-alpha.8, Python v1.0.0-alpha.9, and PHP v1.10.0. The scoped PII overlay is pinned to Envai Teams commit `1f1d2d0fa924d004cc5b439c5f8a3c6f782a1434`. The SDK exposes a scoped 152-operation catalog: the prior 150-operation pin plus protected context and exact client-owned turn admission. The project inventory has 95 operations; the project client intentionally rejects human-only operations, callbacks requiring separate credentials, and internal service operations locally.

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
        protected_context: None,
        tool_pii_fields: None,
        resume_after_seq: None,
    };
    Ok(client.send_chat_message(params, body).await?.turn_id)
}
```

`Client::list_models` exposes `defaults.orchestrator` and `defaults.subagent` as `Option<String>`. An explicitly null default means the role has no configured default (`None`); both keys must be present in the response. A missing key or non-string, non-null value remains a decoding error.

Check the published operation manifest in `contracts/operations.json` for path, query and header names. Use `Client::stream_chat_events` for live chat output; valid unknown event types retain their payload, and a `task.event` retains its outer task identity. A timeout does not imply a failed or safe-to-repeat server mutation.

## Scoped credentials

Use separate clients for separate trust boundaries:

- **Client**: existing project API key; 92 callable operations from the 95-operation project inventory. Three API-key administration methods remain locally unsupported in this mode.
- **HumanSessionClient**: private cookie jar and CSRF token obtained with get_auth_csrf. Call login with the typed LoginRequest, then fetch a fresh CSRF token after login/session rotation before another mutation. Never supplies a bearer. The 100 human/guest methods include two local unsupported paid image mutation stubs (create_image_generation and upload_image), which require a project key on the server.
- **PublicCallbackClient**: no bearer or cookies. Provider, Stripe and ElevenLabs callbacks take exact raw bytes and the caller's signature headers; the SDK does not fabricate provider proofs.
- **InternalServiceClient**: dedicated internal service bearer (not a project key), two private service operations and caller-provided typed provenance.
- **BillingServiceClient**: dedicated deployment HMAC secret, four internal billing operations. Signs the exact root /internal/v1/billing/... wire path and raw JSON bytes, with a fresh timestamp and random nonce. The signing secret is never transmitted.

All scopes reject credential/header substitution. HTTP is permitted on loopback; internal and billing clients provide an explicit new_trusted_private_http opt-in for trusted private service networks only. They never use environment proxies or follow redirects. Mutating requests are not retried. Operation::ALL enumerates 152 distinct IDs; Operation::PROJECT_INVENTORY exposes 95 project IDs. These methods do not grant any additional backend permission; the actual server remains authoritative.

Optional nullable request fields retain the existing Option<T> DTO ABI: None means omission, Some(value) means a supplied value. The seven newly exposed operations with such fields (create/update project, create company billing top-up, update auto-recharge, reserve/settle/release billing) also provide typed *_with_nulls methods. Pass the operation-specific NullField enum to explicitly send null; conflicting nonnull values and duplicate fields are rejected locally. These exact bytes are validated and, for billing, signed. Eleven legacy project operations still use the existing optional-null DTO behavior and need a separate additive compatibility update. Required nullable model defaults preserve explicit null.

## Validate a checkout

```sh
python3 scripts/generate.py --check
PYTHONDONTWRITEBYTECODE=1 python3 scripts/scoped_fixtures.py --check
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
```

The parity tests use the published synthetic fixtures and a local loopback server, not a Teams tenant or a model provider. The optional live PostgreSQL/MySQL tests require isolated, explicitly migrated test databases. Local fixture coverage does not substitute for production integration testing.

### Protected context and field-level PII

See [protected conversation context and tool field policy](docs/protected-context.md).

### Client-owned exact-model turns

`Client::send_chat_message_with_model` submits `ChatMessageWithModelRequest` on the ATP v3 exact-model route for a standalone opted-in agent with `client_turn_context_v1: true` and an empty system prompt. It requires `Idempotency-Key` and the advertised capability. The context includes the exact prompt and inline tools for one turn; the SDK verifies the returned `client_turn_context_digest` against RFC 8785 SHA-256 of the precise submitted context. Ordinary, native, attachment and protected message methods are unchanged. This scoped public addition is sourced from Envai Teams commit `4f3257af2b90e408c03dd8a2ed10cc58ea946975`.
