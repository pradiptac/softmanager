# softmanager

Internal company platform for software licensing, device activation, entitlements, and update distribution.

**Stack:** Rust on Cloudflare Workers · D1 · R2 · React admin · Rust / C# / C++ SDKs (later)

## Phase status

| Phase | Description | Status |
| --- | --- | --- |
| 0 | Cloudflare / Rust feasibility PoC | Complete (local + remote) |
| 1 | Monorepo foundation | Complete (PR stack) |
| 2 | Database schema & migrations | Complete (PR stack) |
| 3 | API contracts / OpenAPI | Complete (PR stack) |
| 4 | Admin authentication & RBAC | Complete (PR stack) |
| 5 | Product & customer management | In progress on this branch |
| 6+ | Licensing engine → SDKs → production | Not started |

**Live API Worker:** https://softmanager-api.technoware.workers.dev

## Prerequisites

- Rust **≥ 1.91** (repo pins `1.100.1` via `rust-toolchain.toml`)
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

Exercise API: `GET /health`, `/poc/d1`, `/poc/r2`, `/poc/crypto`.

## Repository layout

```text
apps/api-worker/     Cloudflare Worker (Rust)
apps/admin/          React + TypeScript admin (Vite)
crates/              Portable domain / crypto / future engines
database/migrations/ D1 SQL
docs/                Architecture and ops docs
scripts/             Local check and dev helpers
.github/workflows/   CI
.cursor/rules/       Agent project rules
```

See [docs/MODULES.md](docs/MODULES.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Environments

Local · development · staging · production — separate D1, R2, Worker secrets, and signing keys. Details: [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

## Secrets

Never commit API tokens, private signing keys, or `.dev.vars` / `.env`. Use `.env.example` and `apps/*/.dev.vars.example` / `.env.example` only.
