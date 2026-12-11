# ADR 0001: Platform architecture

- **Status:** Accepted (Phase 0)
- **Date:** 2026-03-11
- **Deciders:** Softmanager platform engineering

## Context

The company needs a single internal control plane for product licensing, device activation, separate usage/update entitlements, and authenticated software update distribution across multiple company-owned products. The stack must support Rust, C#, and C++ clients with one protocol, offline-capable signed leases, and secure binary delivery.

Cloudflare Workers (Rust/WASM), D1, R2, and Pages were selected as the initial hosting model to keep operations lean while remaining free-tier aware.

## Decision

1. **Monorepo** hosting the API Worker, admin app, portable Rust crates, multi-language SDKs, updater, release tools, migrations, and docs.
2. **Cloudflare Workers + workers-rs** for the versioned REST API (Rust compiled to `wasm32-unknown-unknown`).
3. **Cloudflare D1** for transactional metadata and licensing state (SQLite-compatible migrations only).
4. **Cloudflare R2** for installers, patches, and artifacts; Workers authorize access and clients download directly from R2.
5. **Portable business logic** in Rust crates that do not depend on Worker HTTP handlers or storage bindings, so a later move off Workers remains viable.
6. **Ed25519 + SHA-256** for lease/manifest signatures and artifact integrity; private keys stay server-side (Workers secrets / KMS-like storage), never in SDKs or the admin SPA.
7. **Language-neutral protocol** with conformance tests shared by Rust, C#, and C++ SDKs.
8. **No public multi-tenant SaaS** features (external signup, tenant billing). Multi-product boundaries inside one company account only.

## Consequences

### Positive

- Single deployment surface for all products.
- Strong offline story via short-lived signed leases.
- Binary egress stays on R2, avoiding Worker body/CPU limits for large artifacts.
- Crypto and licensing logic can be unit-tested natively outside Workers.

### Negative / risks

- Worker CPU/memory and Wasm constraints limit in-request work (no heavy diffs/signing of large packages in-request).
- D1 transaction and concurrency semantics require careful activation seat enforcement.
- True S3-style R2 presigned URL minting from a Rust Worker may need AWS SigV4 credentials or an alternative short-lived download token design — validated further in Phase 11.
- Remote Cloudflare deploy requires account credentials not present in every development environment.

### Mitigations

- Keep request handlers thin; push heavy release engineering to `release-tools`.
- Document free-tier quotas, backoff, and upgrade/migration paths in operations docs.
- Phase 0 proves local D1/R2 bindings + Ed25519; Phase 1 scaffolds the monorepo around these decisions.

## Alternatives considered

| Alternative | Why not (now) |
| --- | --- |
| Conventional Axum/Tokio on VMs/K8s | Heavier ops for the initial internal platform; portable crates preserve this escape hatch. |
| KV-only metadata store | Weak relational constraints for licenses/activations/entitlements. |
| Proxy binaries through the Worker | Hits request size/CPU limits; poor for installers. |
| JWT-only offline auth without Ed25519 leases | Harder multi-SDK verification story and key rotation discipline. |

## References

- [ARCHITECTURE.md](../ARCHITECTURE.md)
- [CLOUDFLARE_COMPATIBILITY.md](../CLOUDFLARE_COMPATIBILITY.md)
- Cloudflare Rust Workers: https://developers.cloudflare.com/workers/languages/rust/
