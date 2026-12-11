# softmanager

Internal company platform for software licensing, device activation, entitlements, and update distribution.

**Stack:** Rust on Cloudflare Workers · D1 · R2 · React admin (later) · Rust / C# / C++ SDKs

## Phase status

| Phase | Description | Status |
| --- | --- | --- |
| 0 | Cloudflare / Rust feasibility PoC | Complete (local + remote) |

**Live PoC:** https://softmanager-api-poc.technoware.workers.dev
| 1+ | Foundation → production | Not started |

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/CLOUDFLARE_COMPATIBILITY.md](docs/CLOUDFLARE_COMPATIBILITY.md).

## Prerequisites

- Rust **≥ 1.91** (tested with 1.100.1)
- `wasm32-unknown-unknown`: `rustup target add wasm32-unknown-unknown`
- `worker-build`: `cargo install worker-build` (Linux needs `libssl-dev` and `pkg-config`)
- Node.js 22+ and npm (for Wrangler)

## Quick start (Phase 0 PoC)

```bash
# Native crypto tests
cargo test -p crypto-core

# Install Wrangler for the Worker
cd apps/api-worker
npm install

# Local D1 migration + dev server
npx wrangler d1 migrations apply softmanager-poc --local
npx wrangler dev --local --port 8787
```

Exercise:

- `GET http://127.0.0.1:8787/health`
- `GET http://127.0.0.1:8787/poc/d1`
- `GET http://127.0.0.1:8787/poc/r2`
- `GET http://127.0.0.1:8787/poc/crypto`

Rebuild the Worker Wasm bundle:

```bash
cd apps/api-worker
worker-build --release
```

## Repository layout (Phase 0)

```text
apps/api-worker/     Rust Cloudflare Worker PoC
crates/crypto-core/  Portable Ed25519 + SHA-256
database/migrations/ D1 SQL (PoC table only)
docs/                Architecture, compatibility, ADRs
```

## Secrets

Never commit API tokens, private signing keys, or `.dev.vars`. See `.env.example` and `apps/api-worker/.dev.vars.example`.

Remote deploy uses `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` as Cloud Agent / CI secrets (never commit them). The token needs **Edit** on Workers Scripts, D1, and R2.
