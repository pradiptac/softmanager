# Phase 18 — Security & reliability audit

**Scope:** Softmanager stack through Phase 17 (Worker API, D1/R2, admin SPA, Rust/C#/C++ SDKs, updater-core).  
**Date:** 2026-12-12  
**Method:** Code review + automated tests listed below. Findings that were not verified by a listed test are marked as such.

## Tests actually run

| Suite | Result |
| --- | --- |
| `cargo test --workspace` (local, Phase 18 branch) | Executed as part of this phase |
| `cargo clippy --workspace --all-targets -- -D warnings` | Executed |
| `cargo fmt --all -- --check` | Executed |
| `cd sdks/csharp && dotnet test` | Executed |
| `cd sdks/cpp && ctest` | Executed (when toolchain present) |
| Admin `npm run build` | Executed |
| Live Worker smoke (login, analytics, PoC gate) | Executed against `softmanager-api.technoware.workers.dev` |
| Full adversarial pen-test / load test | **Not run** |
| Production key-rotation drill | **Not run** |

Do not treat this document as a complete third-party penetration test.

## Findings

### Critical

_None open after Phase 18 fixes._ Follow-up hardening (2026-12-15 security re-audit): removed `PASSWORD_RESET_RETURN_TOKEN` from staging/production vars; fail-closed lease seed + license pepper; MFA gate fail-closed; MFA verify attempt budget.

### High (fixed in this phase)

| ID | Finding | Fix |
| --- | --- | --- |
| H1 | Unauthenticated `/poc/d1`, `/poc/r2`, `/poc/crypto` allowed D1 writes, R2 writes, and crypto probes on the live Worker | Gated behind `ALLOW_POC_ROUTES=1`; default **off** (404) |
| H2 | MFA pending cookie was `mfa:{admin_user_id}` (predictable; skips password if cookie forged before TOTP) | Opaque challenge token; hash stored in `mfa_challenges` (migration `0008`); legacy `mfa:` cookies rejected |

### Medium (accepted / tracked)

| ID | Finding | Status |
| --- | --- | --- |
| M1 | Client routes authenticate primarily by knowledge of `activation_id` (UUID) | Accepted for current protocol; rate limits on activation fingerprint; document as bearer-of-id |
| M2 | `update-result` accepts any caller with a valid activation id | Accepted; low impact (telemetry) |
| M3 | Updater CLI trusts local request JSON; mitigated by path allowlist, no command execution | Accepted; tighten with Unix socket + peer credential later |
| M4 | Dev seed admin password documented in repo | Expected for PoC; must not ship to production |
| M5 | Cross-origin admin uses `SameSite=None` + CORS `ALLOWED_ORIGINS` (not SameSite=Strict) | Mitigated by exact-origin CORS; residual CSRF risk if an allowed origin is XSS'd |
| M6 | Download Worker-mode proxies bytes (size-capped); prefer R2 SigV4 GET in production | Documented in UPDATES.md |

### Low

| ID | Finding | Status |
| --- | --- | --- |
| L1 | Root `/` still advertises API existence | Informational |
| L2 | Audit export redacts payloads but list lacks product join filter | Track |
| L3 | D1/R2 quota alerting not automated | See OPERATIONS.md thresholds |

## Positive controls verified in code

- Parameterized D1 statements (no string-concat SQL found in handlers)
- Admin RBAC via `require_permission`
- Sessions: HttpOnly, Secure, SameSite=Strict; token hashed at rest
- Login + activation attempt rate limits
- License keys HMAC-hashed; plaintext once at issue
- Leases/manifests Ed25519 over canonical JSON; private seed in Worker secret
- Upload/download never accept client-supplied object keys
- Updater refuses unsigned plans and path escape; rollback on health failure
- Audit export redacts before/after JSON

## Residual production blockers (Phase 19)

Addressed in code/docs on the Phase 19 branch; still require operator action on real envs:

- [x] Documented separate staging/prod wrangler envs (replace placeholder D1 IDs before deploy)
- [x] `REQUIRE_ADMIN_MFA` for privileged roles (`super_admin`, `license_admin`, `release_manager`)
- [x] `ALLOWED_ORIGINS` CORS + OPTIONS preflight
- [x] [DEPLOYMENT.md](./DEPLOYMENT.md) / [BACKUP_RECOVERY.md](./BACKUP_RECOVERY.md) / [PRODUCTION_READINESS.md](./PRODUCTION_READINESS.md)
- [ ] Provision real prod D1/R2; set distinct secrets; never set `ALLOW_POC_ROUTES` in prod
- [ ] Custom domain + HTTPS; remove/rotate seed credentials
- [ ] Staging restore drill logged
