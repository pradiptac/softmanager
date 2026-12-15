//! Sample: activate → offline validate → show entitlements.
//!
//! ```text
//! LICENSE_KEY=... LICENSE_EMAIL=user@example.com API_BASE=https://api.iotware.store \
//!   cargo run -p rust-sdk --example sample_activate
//! ```

use rust_sdk::{device_info, entitlements, ClientConfig, MemoryLeaseStore, SoftmanagerClient};
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::var("API_BASE").unwrap_or_else(|_| "https://api.iotware.store".into());
    let key = std::env::var("LICENSE_KEY").map_err(|_| "set LICENSE_KEY")?;
    let email = std::env::var("LICENSE_EMAIL").map_err(|_| "set LICENSE_EMAIL")?;
    let product = std::env::var("PRODUCT_CODE").unwrap_or_else(|_| "REMOTEDESK".into());

    let device = device_info(
        "sample-device-1",
        "sample-fingerprint-material",
        Some("sample".into()),
        Some(std::env::consts::OS.into()),
        Some(std::env::consts::ARCH.into()),
    );
    let store = Arc::new(MemoryLeaseStore::default());
    let mut client = SoftmanagerClient::new(ClientConfig::new(base, product), device, store)?;

    client.refresh_public_keys().await?;
    let activated = client.activate(&key, &email).await?;
    println!(
        "activated {} encoding={}",
        activated.activation_id, activated.lease.encoding
    );

    let now: i64 = activated
        .server_time
        .parse()
        .unwrap_or_else(|_| activated.lease.claims.issued_at.parse().unwrap_or(0));
    let offline = client.validate_offline(now)?;
    let ents = entitlements::from_lease(&offline);
    println!(
        "offline ok; features={:?} channels={:?}",
        ents.features, ents.allowed_channels
    );
    Ok(())
}
