# Rust SDK (Phase 9)

Crate: `crates/rust-sdk` (depends on `api-contracts`, `crypto-core`, `domain`, `licensing-core`, `update-core`).

## Capabilities

| Area | Status |
| --- | --- |
| Activate / validate / deactivate | Online against `/api/v1/licenses/*` |
| Public key refresh | `GET /api/v1/keys/lease` |
| Offline lease verify | Ed25519 + device/product binding + optional grace |
| Entitlement view | Features / channels / `updates_until` from lease |
| Updates / download | `check_update` + `authorize_download`; `updates::apply_or_fallback` for `sm-delta-v1` |

## Get the SDK

### Admin ZIP (recommended for offline / vendoring)

**Admin → Developers → SDK downloads → Rust.** The archive is a **self-contained Cargo workspace** that includes `rust-sdk` **and** the five sibling crates. Unzip and:

```bash
cargo check -p rust-sdk
LICENSE_KEY=… API_BASE=https://api.iotware.store PRODUCT_CODE=YOUR_PRODUCT \
  cargo run -p rust-sdk --example sample_activate
```

Path dependency from your app:

```toml
[dependencies]
rust-sdk = { path = "../softmanager-sdk-rust/crates/rust-sdk" }
```

### Git dependency (no ZIP)

```toml
[dependencies]
rust-sdk = { git = "https://github.com/pradiptac/softmanager.git" }
```

Cargo clones the monorepo and resolves the workspace path crates.

### Monorepo checkout

```bash
git clone https://github.com/pradiptac/softmanager.git
cd softmanager
cargo check -p rust-sdk
```

## Usage

```rust
use rust_sdk::{device_info, ClientConfig, MemoryLeaseStore, SoftmanagerClient};
use std::sync::Arc;

let device = device_info("my-device", "fingerprint-material", None, None, None);
let mut client = SoftmanagerClient::new(
    ClientConfig::new("https://api.iotware.store", "REMOTEDESK"),
    device,
    Arc::new(MemoryLeaseStore::default()),
)?;
client.refresh_public_keys().await?;
client.activate("PRODUCT-XXXX-...", "customer@example.com")?;
client.validate_offline(server_time_ms)?;
```

When the license’s customer has a registered email, activation must send that same address (case-insensitive). Create customers with email in Admin → Customers.

API bases: production `https://api.iotware.store`, staging `https://api-staging.iotware.store`.

Sample: `cargo run -p rust-sdk --example sample_activate` with `LICENSE_KEY`, `LICENSE_EMAIL`, and optional `API_BASE` / `PRODUCT_CODE`.

### Periodic validate + update check

Call `SoftmanagerClient::maintenance_tick` on launch and on a timer (e.g. hourly). Persist `MaintenanceState` with the lease. It:

1. Validates online when due (`next_validation_after` or the policy interval), otherwise offline
2. Optionally runs `check_update` when due (best-effort; network failure does not revoke the license)

```rust
let policy = MaintenancePolicy::new("1.2.3", "windows", "x86_64").channel("stable");
let report = client.maintenance_tick(now_ms, &policy, state).await?;
// persist report.state; if report.update.map(|u| u.update_available) == Some(true) → prompt / download
```

Example: `cargo run -p rust-sdk --example sample_maintenance`.

For downloads: `authorize_download` then GET the returned **presigned R2** URL; verify SHA-256 before apply.

## Design notes

- Retries: exponential backoff + jitter, capped (no infinite retry).
- Lease storage: `MemoryLeaseStore` / `FileLeaseStore` (secure storage is the host’s responsibility).
- No background daemon in the SDK — the host owns the timer; `maintenance_tick` is the solid building block.
- Does not re-implement server seat/licensing policy — only verification and UX.
