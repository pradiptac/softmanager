# ADR 0002: API contracts as source of truth

- **Status:** Accepted (Phase 3)
- **Date:** 2026-03-11

## Decision

1. Publish OpenAPI 3.1 under `crates/api-contracts/openapi/openapi.yaml`.
2. Keep serde Rust types in `api-contracts` aligned with that document.
3. Store cross-language fixtures in `sdks/shared-test-vectors/`.
4. SDKs (Rust/C#/C++) must pass conformance against those vectors.

## Consequences

- Handlers must not invent response shapes.
- Signed payload field renames require a versioned migration plan, not a silent change.
