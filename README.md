# softmanager

Internal company platform for software licensing, device activation, entitlements, and update distribution.

**Stack:** Rust on Cloudflare Workers · D1 · R2 · React admin · Rust / C# / C++ / Go SDKs

## Status

Phases 0–25 are implemented on `main` (auth/MFA, products/customers/licenses, activations, leases, releases/R2, updates, multi-language SDKs, admin SPA). See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md).

| Surface | URL |
| --- | --- |
| API production | https://api.iotware.store |
| API staging | https://api-staging.iotware.store |
| Admin production | https://admin.iotware.store |
| Admin staging | https://admin-staging.iotware.store |

Legacy workers.dev hosts may still exist for PoC; prefer `*.iotware.store`.

## Prerequisites

- Rust **≥ 1.91** (repo pins via `rust-toolchain.toml`)
- `rustup target add wasm32-unknown-unknown`
- `cargo install worker-build` (Linux: `libssl-dev`, `pkg-config`)
- Node.js **22+** and npm
- Optional remote deploy: `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_ACCOUNT_ID` (Edit on Workers/D1/R2)

## Exact setup commands

```bash
# Clone and enter
git clone https://github.com/pradiptac/softmanager.git
cd softmanager

# Rust workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build -p crypto-core --target wasm32-unknown-unknown

# API Worker (Wasm bundle + local D1)
cd apps/api-worker
npm ci
worker-build --release
npx wrangler d1 migrations apply softmanager-poc --local
npx wrangler dev --local --port 8787
# or: ../../scripts/dev-api.sh

# Admin (separate terminal)
cd apps/admin
npm ci
cp .env.example .env   # optional; defaults to http://127.0.0.1:8787
npm run dev -- --host 127.0.0.1 --port 5173
# or: ../../scripts/dev-admin.sh

# Full check (fmt, clippy, tests, worker, admin)
./scripts/check.sh

# D1 migrations + constraint tests (local)
./scripts/test-migrations.sh
```

Exercise API: `GET /health` (PoC `/poc/*` routes stay off unless `ALLOW_POC_ROUTES=1`).

## Repository layout

```text
apps/api-worker/     Cloudflare Worker (Rust)
apps/admin/          React + TypeScript admin (Vite)
crates/              Portable domain / crypto / engines / rust-sdk
sdks/                C# / C++ / Go SDKs + shared test vectors
database/migrations/ D1 SQL
docs/                Architecture and ops docs
scripts/             Local check and dev helpers
.github/workflows/   CI
.cursor/rules/       Agent project rules
```

See [docs/MODULES.md](docs/MODULES.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Environments

Local · development · staging · production — separate D1, R2, Worker secrets, and signing keys. Details: [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md). Never set `ALLOW_POC_ROUTES`, `ALLOW_DEV_SECRET_FALLBACK`, or `PASSWORD_RESET_RETURN_TOKEN` on staging/production.

## Secrets

Never commit API tokens, private signing keys, or `.dev.vars` / `.env`. Use `.env.example` and `apps/*/.dev.vars.example` / `.env.example` only. See [docs/SECURITY.md](docs/SECURITY.md).
