# Final acceptance status (guide §21)

Honest status after Phase 19–20 prep. **Checked only when verified on the named environment.** Production cutover is not claimed.

## Environments under test

| Env | API host | Notes |
| --- | --- | --- |
| PoC / development | `https://softmanager-api.technoware.workers.dev` | Live Worker; `/health` reports `phase` of the last **deployed** build (may lag git) |
| Staging | _(not provisioned)_ | Placeholder D1 ID in wrangler |
| Production | _(not provisioned)_ | Placeholder D1 ID in wrangler |

PoC smoke (`./scripts/smoke-api.sh`) last documented run: `/health` 200, `/poc/d1` 404, unauthenticated admin 401, lease public keys 200.

## Platform

| Item | PoC | Staging | Prod |
| --- | --- | --- | --- |
| Multiple products can be managed | Implemented (API + admin); operator verify | | |
| Products have independent configurations | Implemented | | |
| Customers can own multiple licenses | Implemented | | |
| Admin roles and permissions work | Implemented; unauth returns 401 on PoC | | |
| MFA for privileged administrators | Code: MFA enroll/verify + `REQUIRE_ADMIN_MFA` | Set var=`1` | Set var=`1` |

## Licensing

| Item | Status |
| --- | --- |
| Secure key generation / no plaintext storage | Implemented (HMAC hashed); CI tests |
| Perpetual / subscription / trial | Implemented in licensing-core + API |
| Separate update entitlement | Implemented |
| Activation limits concurrency-safe | Conditional insert + unique index; CI |
| Suspend / revoke | Implemented |
| Offline leases | Ed25519 leases; SDKs verify |
| Key rotation | Publish/retire signing keys API |

## Updates

| Item | Status |
| --- | --- |
| Full installers / differentials / base check | Implemented (update-core, release-tools) |
| Signed manifests + SHA-256 | Implemented |
| Direct R2 downloads + short-lived auth | Implemented (SigV4 or Worker GET) |
| Rollback + full installer fallback | updater-core / softmanager-updater |

## SDKs

| Item | Status |
| --- | --- |
| Rust / C# / C++ conformance | CI jobs on every PR |
| Shared test vectors | `sdks/shared-test-vectors` |
| Offline validation consistency | Conformance crates/tests |
| API compatibility documented | `docs/SDK_*.md`, OpenAPI |

## Operations

| Item | Status |
| --- | --- |
| D1 migrations repeatable | `scripts/test-migrations.sh` + CI |
| R2 immutability after publish | Documented + release status rules |
| Logs do not expose secrets | Phase 18 audit; export redaction |
| Quota monitoring | OPERATIONS thresholds + admin analytics |
| Backups tested | Procedure in BACKUP_RECOVERY; **restore drill not logged** |
| Recovery documented | BACKUP_RECOVERY.md |
| Staging/prod secrets separated | Documented; **not provisioned** |
| Security findings resolved | Phase 18 Critical/High fixed; residual ops items open |

## Phase 20 deliverables

- Admin Cloudflare Pages `wrangler.toml` + manual `deploy-admin` workflow (GitHub Environments)
- `scripts/smoke-api.sh`
- Login validation returns 400 on empty/invalid body (Worker must be redeployed to observe on PoC)

## Blocked on human / Cloudflare account

1. Create real staging + production D1/R2; replace placeholder IDs.
2. Set secrets; enable `REQUIRE_ADMIN_MFA`; never set `ALLOW_POC_ROUTES` in prod.
3. Create GitHub Environments with reviewers; add Cloudflare tokens + `VITE_API_BASE_URL`.
4. Deploy Worker `--env staging|production` and Pages; attach custom domains.
5. Run restore drill on staging; check boxes above on that host.
