# Modules created through Phase 1

| Path | Role |
| --- | --- |
| `apps/api-worker` | Cloudflare Worker HTTP edge (Rust/WASM) |
| `apps/admin` | React + TypeScript admin SPA (Vite shell, SDK downloads, help guides, changelog) |
| `VERSION` / `CHANGELOG.md` | Softmanager platform release version and history |
| `crates/crypto-core` | Ed25519 + SHA-256 + CSPRNG |
| `crates/auth-core` | Argon2id passwords, sessions, TOTP MFA, RBAC helpers |
| `crates/domain` | Shared identifiers / status vocabulary |
| `crates/api-contracts` | Rust types + OpenAPI + JSON Schema for `/api/v1` |
| `sdks/shared-test-vectors` | Cross-language request/response fixtures |
| `crates/rust-sdk` | Rust client SDK (activate/validate/offline lease) |
| `crates/sdk-conformance` | Shared vector conformance tests |
| `crates/licensing-core` | Portable licensing engine: keys, status, activation seats, lease sign/verify |
| `crates/entitlement-core` | Usage vs update entitlement evaluation |
| `crates/update-core` | Uploads, releases, manifests, eligibility, `sm-delta-v1` (Phases 10–13) |
| `tools/release-tools` | Trusted offline patch generation (`softmanager-release`) |
| `sdks/csharp` | C# / .NET client SDK (Phase 14) |
| `sdks/cpp` | C++17 client SDK (Phase 15) |
| `sdks/go` | Go client SDK for desktop apps (Phase 21) |
| `crates/updater-core` / `apps/updater` | Staging, verify, apply, rollback (Phase 16) |
| `database/migrations` | D1 SQL migrations (`0001` PoC, `0002` core schema) |
| `database/seeds/dev_seed.sql` | Fake development seed data only |
| `scripts/test-migrations.sh` | Clean local migrate + FK/unique constraint checks |
| `docs/` | Architecture, compatibility, deployment, security |
| `.cursor/rules/` | Project rules for agents |
| `.github/workflows/ci.yml` | Format, clippy, test, worker + admin builds |
| `.github/workflows/deploy-admin.yml` | Manual Cloudflare Pages deploy (staging/production Environments) |
| `apps/admin/wrangler.toml` | Pages project + `dist/` output |
| `scripts/smoke-api.sh` | Repeatable PoC/dev API smoke |
| `docs/ACCEPTANCE.md` | Guide §21 acceptance matrix (honest env status) |
| `scripts/` | `check.sh`, `dev-api.sh`, `dev-admin.sh` |
