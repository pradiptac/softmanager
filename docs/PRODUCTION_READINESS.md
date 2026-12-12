# Production readiness checklist

Use with the guide’s final acceptance list. Check items only when verified.

## Environment separation

- [ ] Staging D1/R2/Worker provisioned (real IDs in wrangler)
- [ ] Production D1/R2/Worker provisioned (real IDs in wrangler)
- [ ] Distinct secrets per env (pepper, lease seed, R2 keys)
- [ ] `ALLOW_POC_ROUTES` unset in staging/prod
- [ ] `REQUIRE_ADMIN_MFA=1` on production
- [ ] `ALLOWED_ORIGINS` set to production admin HTTPS origin(s)

## Security

- [ ] Phase 18 high findings fixed (PoC gate, MFA challenges)
- [ ] No unresolved Critical/High in [SECURITY_AUDIT_PHASE18.md](./SECURITY_AUDIT_PHASE18.md)
- [ ] Privileged admins have MFA enabled
- [ ] Dev seed password not used in production
- [ ] Custom domain + HTTPS on API and admin
- [ ] R2 bucket private; CORS limited to admin origin

## Deploy / ops

- [ ] Migrations applied on staging and production
- [ ] Production smoke tests passed (document hostname + date)
- [ ] Monitoring/alerts wired to [OPERATIONS.md](./OPERATIONS.md) thresholds
- [ ] Backup export tested; [BACKUP_RECOVERY.md](./BACKUP_RECOVERY.md) restore drill on staging
- [ ] GitHub/Cloudflare production approval gate enabled

## Product acceptance (from guide)

Platform, licensing, updates, SDKs, and operations checkboxes in the development guide §21 — verify against staging/prod, not only PoC.
