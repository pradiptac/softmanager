# Security

Phase 1 foundation notes. Full auth/MFA and key management land in Phases 4 and 8.

## Principles

- Private signing keys never leave the Worker secret store / KMS path.
- Admin SPA and SDKs receive public keys only.
- License keys are never stored in plaintext (Phase 6).
- Server-side authorization is authoritative.
- Separate secrets per environment (dev / staging / prod).

## Logging

Do not log API tokens, session cookies, MFA secrets, license plaintext, or signing material.

## Current PoC surface

`/poc/*` routes exist for Phase 0 feasibility only and will be removed or gated before production acceptance.
