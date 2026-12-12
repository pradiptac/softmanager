# Architecture

Internal company control plane for software licensing, activations, entitlements, and update distribution across company-owned products.

## Goals

- One backend serves all company products (product identity is explicit and immutable).
- Usage rights and update rights are separate entitlements.
- Server-side authorization is authoritative; offline access uses signed, expiring leases.
- Private signing keys never ship with clients or the admin frontend.
- Workers authorize downloads; R2 distributes binaries directly.
- Business logic stays portable outside Cloudflare-specific HTTP and storage bindings.

## System context

```text
Administrators
      |
      v
React + TypeScript Admin (Cloudflare Pages)
      |
 HTTPS / versioned REST
      v
Cloudflare Worker (Rust / WASM)  ---- Rate limiting / abuse controls
      |                |
      v                v
   D1 (metadata)    R2 (installers, patches, manifests)
      ^
      |
 Versioned REST API
      |
 +----+----+----------------+
 |         |                |
 v         v                v
Rust SDK  Go SDK  C#/.NET SDK  C++ SDK
      |
 Company applications + updater agents
      |
 Direct R2 downloads (short-lived auth)
```

## Components

### API Worker (`apps/api-worker`)

HTTP routing, authentication/authorization, product/customer/license operations, activation, entitlement evaluation, release lookup, download authorization, audit events, health endpoints.

Must not proxy large installer binaries through the Worker.

### D1

Transactional metadata: products, customers, licenses, entitlements, activations, releases, administrators, audit logs, public signing-key metadata.

Never stores installer binaries or private signing key material.

### R2

Full installers, differential patches, release artifacts, signed manifests when stored as objects. Object keys and integrity metadata live in D1.

### Admin frontend (`apps/admin` — Phase 1+)

Human workflows only. No private signing keys or R2 secret credentials in the browser.

### Domain crates (`crates/*`)

Portable business logic:

| Crate | Responsibility |
| --- | --- |
| `crypto-core` | Ed25519 + SHA-256 primitives (Phase 0) |
| `domain` / `licensing-core` / `entitlement-core` / `update-core` | Phase 1+ |
| `api-contracts` | Shared request/response and lease/manifest schemas |
| `rust-sdk` / `sdk-conformance` | Client SDK and protocol tests |

### External SDKs

Rust, C#, and C++ SDKs implement one language-neutral protocol for activation, validation, offline lease verification, update discovery, and artifact verification.

### Updater

Separate process for staging, verifying, patching, rollback, and restart — not inside the main application process.

## Design constraints (Cloudflare)

- Request handlers stay short; no archive processing, binary diff generation, or heavy installer signing in a Worker request.
- Differential updates always have a full-installer fallback.
- Published release artifacts are immutable after publication.
- Free-tier quotas are monitored, not assumed infinite.
- If Worker limits become material, migrate portable crates to a conventional Rust service (documented upgrade path).

## Phase status

| Phase | Status |
| --- | --- |
| 0 — Compatibility PoC | Complete (local + remote) |
| 1 — Monorepo foundation | Complete |
| 2 — Database schema | Complete |
| 3 — API contracts | Complete |
| 4 — Admin auth | Complete |
| 5 — Products & customers | Complete |
| 6 — Licensing engine | Complete |
| 7 — Device activation | Complete |
| 8 — Cryptographic leases | Complete |
| 9 — Rust SDK | Complete |
| 10 — R2 artifact upload | Complete |
| 11 — Release management | Complete |
| 12 — Update authorization + full downloads | Complete |
| 13 — Differential update toolchain | Complete |
| 14 — C# / .NET SDK | Complete |
| 15 — C++ SDK | Complete |
| 16 — Updater and rollback | Complete |
| 17 — Analytics, audit, operations | Complete |
| 18 — Security audit | Complete |
| 19 — Production deployment prep | Complete (docs/config; cutover not claimed) |
| 20 — Acceptance + Pages deploy scaffolding | Complete (staging/prod Workers smoked) |
| 21 — Go SDK (desktop apps) | Current |

Module inventory: [MODULES.md](./MODULES.md).  
See [CLOUDFLARE_COMPATIBILITY.md](./CLOUDFLARE_COMPATIBILITY.md) and [ADR/0001-platform-architecture.md](./ADR/0001-platform-architecture.md).
