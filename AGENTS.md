# Quality checks

Before finishing, run the checks in .github/workflows/ci.yml, including the public contract snapshot checksum check. Fix failures and rerun the affected checks. Never weaken or remove coverage to get a green result.

Keep the SDK aligned with the published Envai Teams project API and the other official SDKs. Pin imports to public SDK commits and distinguish verified behavior from operation inventory. Do not copy private server files, provider credentials, customer data, or session-only endpoints into this repository.

Use synthetic loopback fixtures for HTTP, SSE and callback coverage. Never run tests against a production tenant or spend model credits. Preserve fail-closed behavior on privacy, client tool validation and retries of uncertain mutations.

Use Conventional Commits and describe only behavior implemented in the code. Do not alter tags or publish a crate without authorization.
