//! Sample: activate once, then run periodic license/update maintenance ticks.
//!
//! ```text
//! LICENSE_KEY=... LICENSE_EMAIL=user@example.com \
//!   API_BASE=https://api.iotware.store PRODUCT_CODE=YOUR_PRODUCT \
//!   cargo run -p rust-sdk --example sample_maintenance
//! ```
//!
//! Host apps should call `maintenance_tick` on launch and on a timer
//! (for example every hour). Persist `MaintenanceState` with the lease.

use rust_sdk::{
    device_info, ClientConfig, LicenseCheckKind, MaintenancePolicy, MaintenanceState,
    MemoryLeaseStore, SoftmanagerClient,
};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let base = std::env::var("API_BASE").unwrap_or_else(|_| "https://api.iotware.store".into());
    let key = std::env::var("LICENSE_KEY").map_err(|_| "set LICENSE_KEY")?;
    let email = std::env::var("LICENSE_EMAIL").map_err(|_| "set LICENSE_EMAIL")?;
    let product = std::env::var("PRODUCT_CODE").unwrap_or_else(|_| "REMOTEDESK".into());
    let version = std::env::var("APP_VERSION").unwrap_or_else(|_| "1.0.0".into());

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
    println!("activated {}", activated.activation_id);

    let mut state = MaintenanceState {
        last_online_validate_ms: Some(now_ms()),
        next_validation_after_ms: rust_sdk::parse_server_instant(
            activated.next_validation_after.as_deref(),
        ),
        ..Default::default()
    };

    let policy = MaintenancePolicy::new(
        version,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
    .channel(std::env::var("CHANNEL").unwrap_or_else(|_| "stable".into()));

    // Simulate launch + a few timer ticks (intervals shortened via env for demos).
    let ticks: u32 = std::env::var("TICKS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);

    for i in 0..ticks {
        let report = client.maintenance_tick(now_ms(), &policy, state).await?;
        state = report.state;
        let kind = match report.license {
            LicenseCheckKind::Online => "online",
            LicenseCheckKind::Offline => "offline",
            LicenseCheckKind::SkippedFresh => "skipped (still valid)",
        };
        println!("tick {i}: license={kind}");
        if let Some(u) = report.update {
            println!(
                "  update_available={} target={:?}",
                u.update_available, u.target_version
            );
        }
        if ticks > 1 {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        }
    }

    Ok(())
}
