# Final acceptance status (guide §21)

Honest status after staging/production Worker cutover (2026-12-12). Production still lacks custom domain + Pages + restore drill.

## Environments under test

| Env | API host | Smoke |
| --- | --- | --- |
| PoC / development | `https://softmanager-api.technoware.workers.dev` | Redeployed stack tip; `/health` phase `20` after redeploy |
| Staging | `https://softmanager-api-staging.technoware.workers.dev` | **Passed** `./scripts/smoke-api.sh` (health 200, poc 404, me 401, keys 200, empty login 400) |
| Production | `https://softmanager-api-prod.technoware.workers.dev` | **Passed** same smoke; `REQUIRE_ADMIN_MFA=1` set; `workers_dev` still true until custom domain |
| Admin staging | `https://softmanager-admin-staging.pages.dev` | Deployed; API CORS allowlisted |
| Admin production | `https://softmanager-admin-prod.pages.dev` | Deployed; API CORS allowlisted |

Distinct `LICENSE_KEY_PEPPER` / `LEASE_SIGNING_SEED` per env. `ALLOW_POC_ROUTES` unset on staging/prod. `ALLOWED_ORIGINS` points at the Pages project origins above.

## Platform

| Item | PoC | Staging | Prod |
| --- | --- | --- | --- |
| Multiple products can be managed | Implemented | DB migrated | DB migrated |
| Products independent configs | Implemented | | |
| Customers multiple licenses | Implemented | | |
| Admin roles/permissions | 401 unauth verified | 401 verified | 401 verified |
| MFA for privileged admins | Code path | Optional | **Enforced** via `REQUIRE_ADMIN_MFA` |

## Licensing / Updates / SDKs

Implemented in prior phases; CI green on stack. Full product workflows need seeded admin users per env (no prod seed credentials).

## Operations

| Item | Status |
| --- | --- |
| D1 migrations repeatable | Applied remote on staging + prod (0001–0008) |
| R2 buckets private | `softmanager-staging-artifacts`, `softmanager-prod-artifacts` created |
| Staging/prod secrets separated | Yes (rotated; values not in git) |
| Security Critical/High | Phase 18 fixed |
| Backups / restore drill | Staging export drill logged 2026-12-12 (see BACKUP_RECOVERY) |
| Pages admin | Deployed on `*.pages.dev`; custom domain optional |
| GitHub Environment approval gate | Workflow present; Environments must be created in GitHub UI |

## Remaining human steps

1. Create GitHub Environments `staging` / `production` with reviewers; add Cloudflare token secrets + `VITE_API_BASE_URL` for CI deploys.
2. Attach custom domains for API + admin; set production `workers_dev = false`; update `ALLOWED_ORIGINS` / rebuild Pages with the new API URL.
3. Seed/create privileged admins with MFA enrolled (no shared seed password in prod).
4. Optional: import export into a fresh D1 to time full RTO.
