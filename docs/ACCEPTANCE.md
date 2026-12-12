# Final acceptance status (guide §21)

Honest status after staging/production Worker cutover (2026-12-12). Production still lacks custom domain + Pages + restore drill.

## Environments under test

| Env | API host | Smoke |
| --- | --- | --- |
| PoC / development | `https://softmanager-api.technoware.workers.dev` | Redeployed stack tip; `/health` phase `20` after redeploy |
| Staging | `https://api-staging.iotware.store` | **Passed** health/CORS on custom domain |
| Production | `https://api.iotware.store` | **Passed**; `REQUIRE_ADMIN_MFA=1`; `workers_dev=false` |
| Admin staging | `https://admin-staging.iotware.store` | Worker Assets; CORS allowlisted |
| Admin production | `https://admin.iotware.store` | Worker Assets; CORS allowlisted (preflight verified) |

Distinct `LICENSE_KEY_PEPPER` / `LEASE_SIGNING_SEED` per env. `ALLOW_POC_ROUTES` unset on staging/prod.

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

1. Create GitHub Environments `staging` / `production` with reviewers; add Cloudflare token secrets + `VITE_API_BASE_URL=https://api.iotware.store` (prod) for CI deploys.
2. Enroll TOTP for `admin@iotware.store` on prod (login → mfa/setup → mfa/confirm), then rotate the one-time bootstrap password and delete `BOOTSTRAP_ADMIN_PASSWORD`.
3. Optional: import export into a fresh D1 to time full RTO.
