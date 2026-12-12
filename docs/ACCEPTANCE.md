# Final acceptance status (guide §21)

Status after Phase 20 cutover on `iotware.store` (2026-12-12).

## Environments

| Env | API | Admin | Notes |
| --- | --- | --- | --- |
| Staging | https://api-staging.iotware.store | https://admin-staging.iotware.store | Smoke + bootstrap admin |
| Production | https://api.iotware.store | https://admin.iotware.store | `REQUIRE_ADMIN_MFA=1`, `workers_dev=false`, MFA enrolled |
| PoC | https://softmanager-api.technoware.workers.dev | — | Dev Worker |

## Verified

- [x] Staging/prod D1 + R2 provisioned; migrations 0001–0008 applied
- [x] Distinct secrets per env; PoC routes 404 on staging/prod
- [x] Custom domains + CORS (`ALLOWED_ORIGINS`)
- [x] Admin MFA enroll UI + `mfa/setup` / `mfa/confirm` / `mfa/verify`
- [x] Prod `super_admin` MFA enrolled (`mfa_enabled=true`)
- [x] Lease signing public keys published (staging + prod)
- [x] Staging D1 export drill logged
- [x] CI green on Phase 20 branch

## Still operator-owned

- [ ] Add prod TOTP secret to your authenticator app (secret was generated at enroll — see agent handoff / rotate if lost)
- [ ] Rotate bootstrap password; delete `BOOTSTRAP_ADMIN_PASSWORD` Worker secrets
- [ ] GitHub Environments `staging`/`production` with reviewers for CI Pages deploys
- [ ] Optional full D1 import RTO timing

## Guide §21 product checkboxes

Platform / licensing / updates / SDKs / ops items remain checked only when exercised end-to-end on staging/prod with real product workflows; CI + smoke cover the control-plane plumbing.
