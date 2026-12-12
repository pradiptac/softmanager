# Cloudflare compatibility report (Phase 0)

**Date:** 2026-03-11  
**Environment:** Cloud Agent VM (local Wrangler/Miniflare)  
**Remote Cloudflare deploy:** Complete — Worker live at `https://softmanager-api.technoware.workers.dev` (D1 `softmanager-poc`, R2 `softmanager-poc-artifacts`). Phase 0 PoC also existed as `softmanager-api-poc`.

## Toolchain verified

| Component | Version / notes | Status |
| --- | --- | --- |
| Rust | 1.100.1 (stable) | Pass |
| `wasm32-unknown-unknown` | via rustup | Pass |
| `worker` / `worker-macros` | 0.9 | Pass |
| `worker-build` | 0.9.0 | Pass (requires Rust ≥ 1.91; OpenSSL dev libs for install) |
| Wrangler | 4.173.1 (local npm in `apps/api-worker`) | Pass |
| Node | 22.x | Pass |

**Note:** Stock environment originally had Rust 1.83, which cannot build current `worker-build`. Phase 0 upgraded to stable 1.100.1. Document Rust ≥ 1.91 for contributors.

## Compatibility matrix

| Requirement | Approach | Proven? | Notes |
| --- | --- | --- | --- |
| Rust Worker compiles for Wasm | `worker-build --release` → `apps/api-worker/build/` | **Yes** | Output: `build/index.js` + `index_bg.wasm`; `main = build/worker/shim.mjs` |
| HTTP routes | `worker::Router` | **Yes** | `/health`, `/poc/*` |
| D1 query/update | `env.d1("DB")` + SQL migration | **Yes (local + remote)** | Local Miniflare + remote `softmanager-poc`; `/poc/d1` upsert+select |
| R2 put/get via binding | `env.bucket("ARTIFACTS")` | **Yes (local + remote)** | Local + remote `softmanager-poc-artifacts`; `/poc/r2` put+get round-trip |
| R2 S3 presigned URLs | AWS SigV4 with R2 API token | **Design only** | R2 **Workers binding cannot** mint presigned URLs. Need `aws4fetch`-equivalent SigV4 in Rust (or short-lived app tokens). See below. |
| Secure random | `getrandom` 0.2 + `js` feature on wasm | **Yes** | Native tests + `/poc/crypto` |
| Ed25519 sign/verify | `ed25519-dalek` 2.2 | **Yes** | Native unit tests; Wasm crate build; Worker route verifies |
| SHA-256 | `sha2` 0.10 | **Yes** | Known vector + R2 object hash |
| JSON / serde | `serde` / `serde_json` | **Yes** | JSON responses |
| Async runtime | workers-rs + `wasm-bindgen-futures` | **Yes** | No Tokio multi-thread runtime |
| Unsupported OS / filesystem | Avoided | **Yes** | No native TLS, no unrestricted FS; OpenSSL only needed to *install* `worker-build` on the host |

## PoC endpoints (local)

```text
GET /health       → { status, service, phase }
GET /poc/d1       → D1 upsert + read of poc_kv
GET /poc/r2       → R2 put + get + sha256
GET /poc/crypto   → Ed25519 sign/verify + CSPRNG + sha256
```

Commands:

```bash
rustup target add wasm32-unknown-unknown
cargo install worker-build   # needs libssl-dev / pkg-config on Linux
cd apps/api-worker && npm install
npx wrangler d1 migrations apply softmanager-poc --local
npx wrangler dev --local --port 8787
```

## Presigned R2 download strategy (Phase 0 finding)

Official docs: [Presigned URLs](https://developers.cloudflare.com/r2/api/s3/presigned-urls/).

- Presigning is **offline AWS SigV4** using R2 S3 API credentials (`Access Key ID` + `Secret Access Key`), not the R2 binding.
- Inside Workers, Cloudflare documents **JavaScript** `aws4fetch` or AWS SDK v3 with `nodejs_compat`.
- For Rust Workers, Phase 11 should implement SigV4 query signing with a Wasm-compatible HMAC-SHA256 crate (or a thin JS interop helper), storing R2 tokens as Worker secrets — never in the admin SPA or SDKs.
- **Fallback:** authorize via Worker-issued short-lived opaque download tokens that a small download Worker or R2 custom domain gate validates, if SigV4-in-Wasm proves costly. Prefer true S3 presign for client direct-to-R2 downloads.

Phase 0 did **not** exercise remote presign (no R2 API token / account).

## Runtime constraints (design reminders)

- Keep handlers short; do not build diffs, large archives, or heavy package signing in-request.
- Watch Worker CPU/memory, D1/R2 quotas, request body limits, subrequests, cold starts.
- Free-tier: implement monitoring, quota-exhaustion errors, client backoff with jitter, upgrade path, and documented migration to a conventional Rust service if limits become material.
- Release profile: `lto = true`, `codegen-units = 1`; do not set `strip = true` (breaks wasm-bindgen feature detection per CF docs).

## Risks and alternatives

| Risk | Severity | Mitigation |
| --- | --- | --- |
| Token must have Edit (not only Read) on Workers/D1/R2 | Medium | Documented; deploy verified with Edit-scoped API token |
| Presign not available via R2 binding | Medium | SigV4 with secrets or tokenized download path (Phase 11) |
| Wasm binary size / CPU for crypto | Low | `ed25519-dalek` + `sha2` proven in PoC; monitor bundle size |
| D1 concurrency for seat limits | High (later) | Phase 7: transactional/conditional writes + stress tests |
| Dependency churn (`worker-build` Rust MSRV) | Low | Pin toolchain in docs/CI (Rust ≥ 1.91) |

## Acceptance checklist (Phase 0)

- [x] Compatibility report exists
- [x] Worker PoC builds
- [x] D1 access demonstrated (local)
- [x] R2 binding approach proven (local); presign approach documented
- [x] Cryptographic approach proven (native + Worker)
- [x] Risks and alternatives documented
- [x] Remote `wrangler deploy` — live Worker + remote D1/R2 exercised

## Next phase

Phase 1 — Monorepo foundation (workspace polish, admin app scaffold, CI, README setup commands, environment separation). Do not start until this report is accepted.
