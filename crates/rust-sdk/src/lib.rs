//! Softmanager Rust client SDK.
//!
//! Online activation/validation against `/api/v1`, plus offline Ed25519 lease checks.
//! Update check + download authorize are available (Phase 12); differential patches come later.

mod client;
mod device;
mod error;
mod lease_store;

pub use client::{ClientConfig, SoftmanagerClient};
pub use device::device_info;
pub use error::SdkError;
pub use lease_store::{FileLeaseStore, LeaseStore, MemoryLeaseStore};

pub mod entitlements {
    //! Client-side entitlement inspection from a verified lease.
    use api_contracts::SignedLease;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct EntitlementView {
        pub features: Vec<String>,
        pub updates_until: Option<String>,
        pub allowed_channels: Vec<String>,
    }

    pub fn from_lease(lease: &SignedLease) -> EntitlementView {
        EntitlementView {
            features: lease.claims.features.clone(),
            updates_until: lease.claims.updates_until.clone(),
            allowed_channels: lease.claims.allowed_channels.clone(),
        }
    }
}

pub mod updates {
    //! Re-exports for update discovery helpers (full downloads in Phase 12).
    pub use crate::SoftmanagerClient;
}
