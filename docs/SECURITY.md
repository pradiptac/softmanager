# Security

## Principles

- Private signing keys never leave the Worker secret store / KMS path.
- Admin SPA and SDKs receive public keys only.
- License keys are never stored in plaintext: HMAC-SHA256 with `LICENSE_KEY_PEPPER`, hint only in DB; plaintext returned once at issue.
- Server-side authorization is authoritative.
- Separate secrets per environment (dev / staging / prod).

## Administrator authentication (Phase 4)

| Control | Implementation |
| --- | --- |
| Passwords | Argon2id via `auth-core` (`hash_password` / `verify_password`) |
| Sessions | Opaque token in `HttpOnly; Secure; SameSite=None` cookie `softmanager_session` (cross-origin admin SPA on a different origin); only SHA-256 hash stored in `admin_sessions`. MFA login also returns a short-lived `mfa_token` in the JSON body for verify when cookies are withheld. `SameSite=None` does **not** provide CSRF protection — rely on CORS `ALLOWED_ORIGINS` exact match and avoid credentialed requests from untrusted origins. |
| MFA | TOTP (RFC 6238) when `admin_users.mfa_enabled=1`; secret in `mfa_secret` (never returned to clients) |
| Login rate limit | `login_attempts` table — 10 failures / 15 minutes / email |
| MFA verify rate limit | Per `mfa_challenges` row — 8 failed TOTP attempts then challenge deleted |
| RBAC | Role codes → permission codes; `auth_core::has_permission`; enforced in handlers via `require_permission` |
| Audit | `admin.login` events in `audit_logs` (no passwords/tokens) |
| Password change | `POST /api/v1/admin/auth/password/change` (session + current password); revokes other sessions and re-issues cookie |
| Password reset | `password_reset_tokens` (SHA-256 hashed, 1h TTL); `POST .../password/forgot` + `POST .../password/reset`; max 5 requests/hour/account |
| Reset delivery | Staging/production must **not** set `PASSWORD_RESET_RETURN_TOKEN`. Deliver via **Resend** (`RESEND_API_KEY`, `PASSWORD_RESET_FROM`, `ADMIN_PUBLIC_BASE_URL`) and/or `PASSWORD_RESET_WEBHOOK_URL` (+ optional `PASSWORD_RESET_WEBHOOK_SECRET`). Local/PoC may return the token in JSON. Break-glass: `./scripts/bootstrap-admin.sh`. See [PASSWORD_RESET.md](./PASSWORD_RESET.md). |

### Roles (least privilege)

- `super_admin` — full listed permissions including `admins.write`
- `license_admin` — products.read, licenses.read/write, audit.read
- `release_manager` — products.read, releases.write, audit.read
- `support_operator` — products.read, licenses.read, audit.read
- `auditor` — read-only

Dev seed user: `admin@example.test` / `ChangeMe-Dev-Only!` (local/dev only).

Production: set `REQUIRE_ADMIN_MFA=1` so privileged roles (`super_admin`, `license_admin`, `release_manager`) must enroll TOTP before other admin APIs. Password login still issues a session with `mfa_setup_required=true`; call `POST /api/v1/admin/auth/mfa/setup` then `POST /api/v1/admin/auth/mfa/confirm` with a TOTP code. Set `ALLOWED_ORIGINS` for the admin SPA HTTPS origin(s).

Bootstrap: `./scripts/bootstrap-admin.sh staging|production [email]` applies `database/seeds/rbac_bootstrap.sql` and creates a `super_admin` (password printed once + `BOOTSTRAP_ADMIN_PASSWORD` secret).

## Logging

Do not log API tokens, session cookies, MFA secrets, license plaintext, or signing material.

Activation (Phase 7): failed attempts are rate-limited by device fingerprint hash; invalid keys return a uniform `LICENSE_INVALID` without revealing key existence. Seat allocation uses conditional D1 inserts plus overflow rollback.

Leases (Phase 8): Ed25519 over canonical JSON; private seed only in `LEASE_SIGNING_SEED`. See [LEASES.md](./LEASES.md) for threat model and rotation.

## Secret fail-closed (staging / production)

| Secret | Behavior |
| --- | --- |
| `LICENSE_KEY_PEPPER` | Required; refuses the committed `softmanager-dev-pepper-change-me` default |
| `LEASE_SIGNING_SEED` | Required 32-byte hex; refuses the committed `0101…01` default |
| `ALLOW_DEV_SECRET_FALLBACK=1` | Local/PoC only — permits the defaults above. **Never** set on staging/production |

## PoC surface (Phase 18)

`/poc/*` routes are **disabled by default**. Set Worker var/secret `ALLOW_POC_ROUTES=1` only in throwaway environments. See [SECURITY_AUDIT_PHASE18.md](./SECURITY_AUDIT_PHASE18.md).

MFA challenges use opaque cookies hashed in `mfa_challenges` (never `mfa:{user_id}`). When `REQUIRE_ADMIN_MFA=1`, MFA enrollment checks fail closed on DB errors (privileged APIs denied).
