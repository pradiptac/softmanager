# Deployment (Phase 19)

## Environments

| Env | Worker name | D1 | R2 | Notes |
| --- | --- | --- | --- | --- |
| development (default) | `softmanager-api` | `softmanager-poc` | `softmanager-poc-artifacts` | `https://softmanager-api.technoware.workers.dev` |
| staging | `softmanager-api-staging` | `softmanager-staging` | `softmanager-staging-artifacts` | `https://softmanager-api-staging.technoware.workers.dev` — provisioned |
| production | `softmanager-api-prod` | `softmanager-prod` | `softmanager-prod-artifacts` | `https://softmanager-api-prod.technoware.workers.dev` — provisioned; flip `workers_dev=false` after custom domain |

Configured in `apps/api-worker/wrangler.toml` as top-level + `[env.staging]` / `[env.production]` (`[env.development]` mirrors PoC).

**Never** copy production signing seeds, license peppers, R2 S3 keys, or customer data into staging/dev.

## One-time Cloudflare setup (per env)

1. Create D1 database; paste real `database_id` into wrangler env block.
2. Create **private** R2 bucket (no public access). Configure CORS for the admin origin only (PUT/GET/HEAD as needed for presigned uploads).
3. Create Worker; bind D1 + R2.
4. Set secrets (separate values per env):
   - `LICENSE_KEY_PEPPER` (required; Worker refuses the committed dev default)
   - `LEASE_SIGNING_SEED` (32-byte hex; required; Worker refuses the committed `0101…01` default)
   - **Required for client update downloads:** `R2_ACCESS_KEY_ID`, `R2_SECRET_ACCESS_KEY`, `R2_ACCOUNT_ID`, `R2_BUCKET_NAME` (SigV4 presigned GET to R2; Worker proxy is off by default)
   - Optional: `ALLOW_WORKER_DOWNLOAD_PROXY=1` — local/PoC only; never set on staging/production
   - Optional: `ALLOWED_ORIGINS` (comma-separated admin SPA origins)
   - Production: `REQUIRE_ADMIN_MFA=1`
   - Never set `ALLOW_POC_ROUTES=1`, `ALLOW_DEV_SECRET_FALLBACK=1`, or `PASSWORD_RESET_RETURN_TOKEN=1` on staging/production
5. Apply migrations:  
   `npx wrangler d1 migrations apply <db-name> --env <env> --remote`
6. Deploy:  
   `npx wrangler deploy --env <env>`
7. Admin SPA (Cloudflare Pages):  
   - `apps/admin/wrangler.toml` (`pages_build_output_dir = "dist"`)  
   - Build with `VITE_API_BASE_URL` set to the Worker HTTPS URL  
   - Deploy via GitHub Actions workflow **Deploy admin (Pages)** (`workflow_dispatch` → `staging` or `production`) or:  
     `cd apps/admin && npm ci && VITE_API_BASE_URL=https://… npm run build && npx wrangler pages deploy dist --project-name <name>`
8. Attach custom domain to Worker and Pages (production); TLS terminates at Cloudflare.

## CI/CD approval

- Stacked PRs merge bottom-up after required checks (Rust, migrations, admin, C#, C++).
- Create GitHub Environments `staging` and `production`. Require reviewers on `production`.
- Store per-environment: secrets `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID`; vars `VITE_API_BASE_URL`, `PAGES_PROJECT_NAME`.
- Admin Pages deploy is **manual only** (`workflow_dispatch`); Worker deploy remains `wrangler deploy --env …` with the same human gate.
- Do not auto-deploy `main` to production without approval.

## Smoke after deploy (must actually pass)

```bash
BASE=https://<worker-host>
curl -fsS "$BASE/health"
curl -fsS -o /dev/null -w '%{http_code}\n' "$BASE/poc/d1"   # expect 404
# Admin login → analytics summary → issue/activate smoke as appropriate
```

## Status (2026-12-12)

Staging and production D1/R2 are provisioned, migrations applied through the latest `database/migrations` (include `0010_mfa_challenge_attempts` on next deploy), distinct secrets set, Workers + admin Pages deployed, CORS allowlisted, smoke passed, and a staging D1 export drill logged. Password-reset mailer/webhook and ops alert hooks are implemented — set `RESEND_API_KEY` / `PASSWORD_RESET_WEBHOOK_URL` and `OPS_ALERT_WEBHOOK` per env (see [PASSWORD_RESET.md](./PASSWORD_RESET.md), [OPERATIONS.md](./OPERATIONS.md)). Remaining: GitHub Environment reviewers for CI deploys. See [ACCEPTANCE.md](./ACCEPTANCE.md).

| Surface | URL |
| --- | --- |
| API production | https://api.iotware.store (`workers_dev=false`) |
| API staging | https://api-staging.iotware.store |
| Admin production | https://admin.iotware.store |
| Admin staging | https://admin-staging.iotware.store |
| Legacy workers.dev / pages.dev | Still exist for staging/PoC; prefer `*.iotware.store` |

Custom domains are Cloudflare Worker custom hostnames on zone `iotware.store`. Admin is served via Worker Assets (`softmanager-admin-*-assets`) so domains can be attached without Zone DNS Edit on the API token.
