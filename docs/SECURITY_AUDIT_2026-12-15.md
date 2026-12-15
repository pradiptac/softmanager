# Security & codebase audit — 2026-12-15

Follow-up to [SECURITY_AUDIT_PHASE18.md](./SECURITY_AUDIT_PHASE18.md). Method: automated security-review agent + manual Worker/SDK/docs inspection. Full adversarial pen-test was **not** run.

## Fixed in this pass

| Sev | Finding | Fix |
| --- | --- | --- |
| Critical | Staging/production returned password-reset tokens in JSON (`PASSWORD_RESET_RETURN_TOKEN=1`) | Removed from staging/prod `wrangler.toml` vars; docs updated |
| High | `LEASE_SIGNING_SEED` fell back to committed `0101…01` | Fail-closed unless `ALLOW_DEV_SECRET_FALLBACK=1` (local only) |
| High | `LICENSE_KEY_PEPPER` fell back to committed weak pepper | Shared `secrets::license_key_pepper` fails closed the same way |
| Medium | `REQUIRE_ADMIN_MFA` skipped gate on DB/lookup errors | Fail closed → `MFA_SETUP_REQUIRED` / `500` |
| Medium | MFA verify had no attempt budget | Migration `0010` + 8 failures per challenge then delete |
| High | Activation rate-limit compared ISO `created_at` to millis cutoff | Cutoff uses `ms_to_iso` |
| High | Lease `issued_at`/`not_before` were ISO while `expires_at` was millis (broke C#/Go/C++ parsers) | All lease claim times are epoch-millis; SDKs parse millis or RFC3339 |
| Medium | Login counted success before MFA completed | Success recorded only after MFA verify (or password-only login) |
| Low | Docs claimed SameSite=Strict CSRF mitigation | Corrected to `SameSite=None` + CORS residual risk |
| Low | README / health version drift | README status + health `1.1.0` |

## Accepted / deferred

| Item | Notes |
| --- | --- |
| Activation UUID as client bearer | Phase 18 M1 |
| CSRF double-submit for cross-origin admin | Mitigated by exact `ALLOWED_ORIGINS`; harden later if needed |
| Mailer for password reset | Required for operator UX without break-glass bootstrap |
| HSM/KMS lease signing | Documented migration path in LEASES.md |
| One-time download tokens / concurrent seat TOCTOU | Track; R2 presign is preferred download path |
| Port `maintenance_tick` to C#/Go/C++ | Rust-only helper for now |

## Deploy notes

1. Apply D1 migration `0010_mfa_challenge_attempts` on staging and production.
2. Redeploy Workers so `PASSWORD_RESET_RETURN_TOKEN` is unset and fail-closed secret loading is live.
3. Confirm staging/prod still have real `LICENSE_KEY_PEPPER` and `LEASE_SIGNING_SEED` secrets (not defaults).
