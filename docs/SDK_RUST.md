# Rust SDK (Phase 9)

Crate: `crates/rust-sdk`.

## Capabilities

| Area | Status |
| --- | --- |
| Activate / validate / deactivate | Online against `/api/v1/licenses/*` |
| Public key refresh | `GET /api/v1/keys/lease` |
| Offline lease verify | Ed25519 + device/product binding + optional grace |
| Entitlement view | Features / channels / `updates_until` from lease |
| Updates / download | `check_update` + `authorize_download`; `updates::apply_or_fallback` for `sm-delta-v1` |

## Usage

```rust
use rust_sdk::{device_info, ClientConfig, MemoryLeaseStore, SoftmanagerClient};
use std::sync::Arc;

let device = device_info("my-device", "fingerprint-material", None, None, None);
let mut client = SoftmanagerClient::new(
    ClientConfig::new("https://softmanager-api.example", "REMOTEDESK"),
    device,
    Arc::new(MemoryLeaseStore::default()),
)?;
client.refresh_public_keys().await?;
client.activate("PRODUCT-XXXX-...")?;
client.validate_offline(server_time_ms)?;
```

Sample: `cargo run -p rust-sdk --example sample_activate` with `LICENSE_KEY` and optional `API_BASE` / `PRODUCT_CODE`.

## Design notes

- Retries: exponential backoff + jitter, capped (no infinite retry).
- Lease storage: `MemoryLeaseStore` / `FileLeaseStore` (secure storage is the host’s responsibility).
- Does not re-implement server seat/licensing policy — only verification and UX.
