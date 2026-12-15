# Production readiness checklist

Use with the development guide §21 final acceptance list. Check items only when verified on the target environment (staging or production). PoC smoke alone does not satisfy production rows.

## Environment separation

- [x] Staging D1/R2/Worker provisioned (real IDs in wrangler)
- [x] Production D1/R2/Worker provisioned (real IDs in wrangler)
- [x] Distinct secrets per env (pepper, lease seed; R2 S3 keys optional)
- [x] `ALLOW_POC_ROUTES` unset in staging/prod
- [x] `REQUIRE_ADMIN_MFA=1` on production
- [x] `ALLOWED_ORIGINS` set to production admin HTTPS origin (`https://admin.iotware.store`)

## Security

- [ ] Phase 18 high findings fixed (PoC gate, MFA challenges)
- [ ] No unresolved Critical/High in [SECURITY_AUDIT_PHASE18.md](./SECURITY_AUDIT_PHASE18.md)
- [ ] Privileged admins have MFA enrolled
- [ ] Dev seed password not used in production
- [ ] Custom domain + HTTPS on API and admin
- [ ] R2 bucket private; CORS limited to admin origin

## Deploy / ops

- [x] Migrations applied on staging and production
- [x] Production smoke tests passed (`softmanager-api-prod.technoware.workers.dev`, 2026-12-12)
- [x] Monitoring/alerts wired to [OPERATIONS.md](./OPERATIONS.md) thresholds (cron + optional `OPS_ALERT_WEBHOOK`; CF console steps documented)
- [x] Backup export tested; staging export drill logged in [BACKUP_RECOVERY.md](./BACKUP_RECOVERY.md)
- [ ] GitHub/Cloudflare production approval gate enabled

## Platform (guide §21)

- [ ] Multiple products can be managed
- [ ] Products have independent configurations
- [ ] Customers can own multiple licenses
- [ ] Admin roles and permissions work
- [ ] MFA is enabled for privileged administrators

## Licensing

- [ ] License keys are securely generated
- [ ] Plaintext keys are not stored
- [ ] Perpetual and subscription models work
- [ ] Trial licensing works
- [ ] Update entitlement is separate
- [ ] Activation limits are concurrency-safe
- [ ] Suspension and revocation work
- [ ] Offline leases work
- [ ] Key rotation works

## Updates

- [ ] Full installers work
- [ ] Differential patches work
- [ ] Patch base compatibility is checked
- [ ] Signed manifests are verified
- [ ] SHA-256 is checked
- [ ] Publisher signatures are checked where applicable
- [ ] Downloads are direct from R2
- [ ] Short-lived authorization works
- [ ] Rollback works
- [ ] Full installer fallback works

## SDKs

- [ ] Rust SDK passes conformance tests
- [ ] C# SDK passes conformance tests
- [ ] C++ SDK passes conformance tests
- [ ] Shared test vectors are used
- [ ] Offline validation works consistently
- [ ] API compatibility is documented

## Operations (guide §21)

- [ ] D1 migrations are repeatable
- [ ] R2 artifacts are immutable after publication
- [ ] Logs do not expose secrets
- [x] Quota monitoring exists (documented CF D1/R2 checks at 70%/90%; Worker validation-ratio alerts)
- [ ] Backups are tested
- [ ] Recovery procedure is documented
- [ ] Production/staging secrets are separated
- [ ] Security findings are resolved

## Status note

Phase 19 delivers the **documented, repeatable** deploy/recovery process and prod guards in code/config. Phase 20 adds Pages deploy scaffolding, smoke script, and an honest matrix in [ACCEPTANCE.md](./ACCEPTANCE.md). Leaving checklist boxes unchecked is intentional until each item is verified on a real staging/production hostname.
