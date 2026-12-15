# Advanced Software Integration Guide

How to embed Softmanager licensing (and desktop updates) into a company product.

## 1. Choose an SDK

| Language | Path | Docs |
| --- | --- | --- |
| Rust | `crates/rust-sdk` (+ sibling crates) | [SDK_RUST.md](./SDK_RUST.md) |
| Go | `sdks/go` | [SDK_GO.md](./SDK_GO.md) |
| C# / .NET 8 | `sdks/csharp` | [SDK_CSHARP.md](./SDK_CSHARP.md) |
| C++17 | `sdks/cpp` | [SDK_CPP.md](./SDK_CPP.md) |
| Swift (iOS / macOS licensing) | `sdks/swift` | [SDK_SWIFT.md](./SDK_SWIFT.md) |
| Kotlin (Android / JVM licensing) | `sdks/kotlin` | [SDK_KOTLIN.md](./SDK_KOTLIN.md) |

Mobile apps: see [MOBILE_LICENSING.md](./MOBILE_LICENSING.md). Softmanager does not deliver App Store / Play updates.

Download ZIPs from **Admin → Developers → SDK downloads**, or clone the repository.

**Rust note:** the downloadable ZIP is a mini-workspace that includes `rust-sdk` and its path dependencies (`api-contracts`, `crypto-core`, `domain`, `licensing-core`, `update-core`). Alternatively:

```toml
rust-sdk = { git = "https://github.com/pradiptac/softmanager.git" }
```

Point the client at the environment API base:

- Production: `https://api.iotware.store`
- Staging: `https://api-staging.iotware.store`

## 2. Product identity

Create a product in the admin panel (**Products**) and note the immutable `product_code`. Every activate / validate / update call must use that code.

## 3. License lifecycle (online)

1. Operator issues a license for a customer + product (**Licenses**). Plaintext key is shown **once**.
2. App calls `POST /api/v1/licenses/activate` with license key + **registered customer email** + stable `device_id` / fingerprint.
3. Periodically call `POST /api/v1/licenses/validate` (or Rust `maintenance_tick`) — on launch and on a timer; honor `next_validation_after` when present.
4. On uninstall / seat reclaim, call deactivate.

Seat limits and license status (active / suspended / revoked) are enforced server-side.

## 4. Offline leases

Successful activation/validation returns a signed Ed25519 lease. SDKs verify:

- Signature against published public keys (`GET /api/v1/keys/lease`)
- Device / product binding
- Time windows and offline grace

Never ship private signing seeds. Clients only store public keys + the lease blob.

## 5. Updates

1. `POST /api/v1/updates/check` with activation, product, current version, platform, architecture, channel (manual button and/or automatic timer in your app).
2. If eligible, `download-authorize`; the client **GETs a short-lived presigned R2 URL** (not via Worker proxy). Requires R2 S3 API secrets on the Worker.
3. Verify SHA-256 before apply. Prefer the Softmanager updater flow for staging/rollback ([UPDATER.md](./UPDATER.md)).

Differentials use the `sm-delta-v1` envelope when published ([DIFFERENTIALS.md](./DIFFERENTIALS.md)).

## 6. Entitlements

Usage rights and update rights are separate. A lifetime usage license may still have an expiring `updates_until`. Read features/channels from the lease claims rather than hard-coding SKUs in the client.

## 7. Conformance

Run shared vectors under `sdks/shared-test-vectors/` (also downloadable from the admin SDK page) so Go/Rust/C#/C++ agree on canonical JSON and lease verification.

## 8. Production checklist

- [ ] Staging smoke against `api-staging.iotware.store`
- [ ] Correct `product_code` and channel
- [ ] Device ID stable across upgrades
- [ ] Lease verify works offline after first online session
- [ ] Update path verifies hashes and handles fallback to full installer
