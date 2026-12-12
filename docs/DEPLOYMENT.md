# Deployment (Phase 19)

## Environments

| Env | Worker name | D1 | R2 | Notes |
| --- | --- | --- | --- | --- |
| development (default) | `softmanager-api` / `softmanager-api-dev` | `softmanager-poc` | `softmanager-poc-artifacts` | PoC / agent smoke |
| staging | `softmanager-api-staging` | `softmanager-staging` | `softmanager-staging-artifacts` | Replace placeholder `database_id` before first deploy |
| production | `softmanager-api-prod` | `softmanager-prod` | `softmanager-prod-artifacts` | `workers_dev = false`; custom domain + HTTPS |

Configured in `apps/api-worker/wrangler.toml` as `[env.development]`, `[env.staging]`, `[env.production]`.

**Never** copy production signing seeds, license peppers, R2 S3 keys, or customer data into staging/dev.

## One-time Cloudflare setup (per env)

1. Create D1 database; paste real `database_id` into wrangler env block.
2. Create **private** R2 bucket (no public access). Configure CORS for the admin origin only (PUT/GET/HEAD as needed for presigned uploads).
3. Create Worker; bind D1 + R2.
4. Set secrets (separate values per env):
   - `LICENSE_KEY_PEPPER`
   - `LEASE_SIGNING_SEED` (32-byte hex)
   - Optional: `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_ACCOUNT_ID`, `R2_BUCKET_NAME`
   - Optional: `ALLOWED_ORIGINS` (comma-separated admin SPA origins)
   - Production: `REQUIRE_ADMIN_MFA=1`
   - Never set `ALLOW_POC_ROUTES=1` in production
5. Apply migrations:  
   `npx wrangler d1 migrations apply <db-name> --env <env> --remote`
6. Deploy:  
   `npx wrangler deploy --env <env>`
7. Admin SPA (Cloudflare Pages or static host): build `apps/admin` with `VITE_API_BASE_URL` pointing at the Worker HTTPS URL / custom domain.
8. Attach custom domain to Worker (production); TLS terminates at Cloudflare.

## CI/CD approval

- Stacked PRs merge bottom-up after required checks (Rust, migrations, admin, C#, C++).
- Production deploy should require a human approval gate (Cloudflare/GitHub Environment `production` with reviewers). This repository documents the gate; wire the GitHub Environment when the org enables it.
- Do not auto-deploy `main` to production without approval.

## Smoke after deploy (must actually pass)

```bash
BASE=https://<worker-host>
curl -fsS "$BASE/health"
curl -fsS -o /dev/null -w '%{http_code}\n' "$BASE/poc/d1"   # expect 404
# Admin login → analytics summary → issue/activate smoke as appropriate
```

## Status of this PoC account

The live `softmanager-api.technoware.workers.dev` Worker is the **development/PoC** deployment. Staging and production database IDs in wrangler remain placeholders until provisioned — **production deployment is not claimed complete** until those resources exist, migrations apply, secrets are set, and the smoke list above succeeds on the production hostname.
