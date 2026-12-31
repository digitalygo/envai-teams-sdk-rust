# Protected conversation context and tool field policy

The PII protocol is opt-in per protected chat turn. It requires the server's
`protected_client_context_v1` capability to restore a previously certified
context, and `tool_pii_policy_v1` for explicit tool field policies and opt-ins.

After a successful terminal event, recover the matching turn's snapshot using
`GET /atp/v3/chats/{chat_id}/protected-context?turn_id=...`. The SDK verifies that
the response identifies the requested turn and validates its shape. Persist
**the complete snapshot atomically** in encrypted, access-controlled storage
for that logical chat, including the signed `source_seq`, dictionary revision,
dictionary, messages and receipt. Retain the last observed event cursor
separately. Never log the transcript, receipt or dictionary; delete the snapshot
and associated dictionary when deleting the client chat.

On the next protected message, send the exact unchanged snapshot as
`protected_context`, `anonymize: true`, a fresh idempotency key and the last
observed cursor as `resume_after_seq`. The latter must not precede the signed
`source_seq`. Ordinary restoration does not require the separate dictionary
field; the separate field is an append-only overlay for new mappings acquired
since the last certified turn. Do not edit the signed dictionary or substitute
a different chat's context. Never use the plain context import for protected
history. Server authorization, signature verification and source scope remain
authoritative.

Protected context errors retain only safe HTTP status and the exact protocol
recovery codes: GET 409/503 `protected_context_unavailable`, protected POST
422 `invalid_protected_context`, and protected POST 409
`protected_context_conflict`. All other server-supplied diagnostic strings,
details, and request identifiers are redacted; never retry an uncertain
mutation without reconciliation.

Tool registry definitions now support `pii.input` and `pii.output` mapping
JSON Pointer paths to `none`, `required`, or `optional`. Unlisted fields are
none. Required fields are always analyzed; a tool declaring required fields
fails closed if invoked without a protected turn. Optional fields are analyzed
only when selected, and none fields are never analyzed. A
trusted tool author must classify fields according to their sensitivity.
Per-message `tool_pii_fields` selects optional input/output paths for that
message only; `pii_fields` on a pending tool result applies to that exact call.
Omission does not carry selections forward, and neither override disables
required or enables a none field. A policy update with an empty object clears
the previous policy; omitting it leaves the previous policy unchanged.

This SDK uses a scoped 151-operation effective contract: the reviewed historical
150-operation source plus the new protected-context route and selected PII
schemas, explicitly tied to a separate Teams source pin. Other unrelated
recent Teams routes are not added by this upgrade.

## Rust

The protected snapshot response can be converted without changing its wire
representation using `let protected: ProtectedContextInput = snapshot.into();`.
Set `protected_context: Some(Box::new(protected))`,
`anonymize: Some(true)` and `resume_after_seq: Some(last_observed_sequence)`
on `ChatMessageRequest`; supply an `Idempotency-Key` in the request
parameters. For tool policy creation use a `ToolPIIPolicy`, with mode enum
`ToolPIIFieldMode::{None, Required, Optional}`.
For one call use `ToolResult::json(value)?.with_pii_fields(vec!["/response".into()])`
or supply `ToolOutputRequest.pii_fields` explicitly. The absence of that field
means no per-call opt-in.
