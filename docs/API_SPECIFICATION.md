# API specification

Canonical machine-readable contract: [`crates/api-contracts/openapi/openapi.yaml`](../crates/api-contracts/openapi/openapi.yaml).

Rust types: crate `api-contracts`.  
Shared SDK vectors: [`sdks/shared-test-vectors/`](../sdks/shared-test-vectors/).

## Versioning

- Path prefix: `/api/v1`
- Within a major version, response fields may be added (additive) but signed lease/manifest claim semantics must not change silently.
- Deprecations are documented in OpenAPI `description` and release notes before removal in a future major.

## Request IDs

Every response (including errors) should carry a `request_id` (header `X-Request-Id` and/or error body). Clients and audit logs correlate on this value.

## Idempotency

| Operation | Behaviour |
| --- | --- |
| Activate | Reactivation of the same active device is idempotent |
| Deactivate | Idempotent: second call returns `already_deactivated: true` |
| Download authorize | New short-lived URL each call; entitlement rechecked |
| Admin issue license | Not idempotent unless `Idempotency-Key` is supplied (Phase 6+) |

## Error envelope

```json
{
  "error": {
    "code": "LICENSE_EXPIRED",
    "message": "The license is not currently valid.",
    "request_id": "request-id",
    "retryable": false
  }
}
```

Do not reveal whether a guessed license key partially matches a customer or product (`LICENSE_INVALID` covers unknown/mismatch).

## Authz notes

- Client routes authenticate via license key / activation context (Phases 7–8).
- Admin routes require server-side session + RBAC (Phase 4). React UI hiding is not authorization.
- Download authorize never accepts arbitrary R2 object keys from clients — only `release_file_id`.

## Signed payloads

- Offline lease: `SignedLease` / `LeaseClaims` — Ed25519 over canonical JSON.
- Update manifest: `SignedUpdateManifest` / `UpdateManifest`.
- Usage vs update rights are separate (`updates_until`, `allowed_channels`).

## Handler status

Client update routes (`/api/v1/updates/check`, `/download-authorize`, tokenized `/download/:token`) are implemented in Phase 12. See [UPDATES.md](./UPDATES.md).
