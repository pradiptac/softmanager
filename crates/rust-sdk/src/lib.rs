//! Softmanager Rust client SDK.
//!
//! Online activation/validation against `/api/v1`, plus offline Ed25519 lease checks.
//! Update check + download authorize are available (Phase 12); differential patches come later.

mod client;
mod device;
mod error;
mod lease_store;
mod maintenance;

pub use client::{ClientConfig, SoftmanagerClient};
pub use device::device_info;
pub use error::SdkError;
pub use lease_store::{FileLeaseStore, LeaseStore, MemoryLeaseStore};
pub use maintenance::{
    parse_server_instant, update_check_due, validation_due, LicenseCheckKind, MaintenancePolicy,
    MaintenanceReport, MaintenanceState,
};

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
    //! Update discovery + differential apply helpers.
    use update_core::{apply_patch, DeltaError};

    pub use crate::SoftmanagerClient;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum PatchOutcome {
        Applied(Vec<u8>),
        FallbackToFull { reason: String },
    }

    /// Apply a differential patch. On any failure, recommend full installer fallback
    /// without mutating the existing application bytes.
    pub fn apply_or_fallback(base: &[u8], patch: &[u8]) -> PatchOutcome {
        match apply_patch(base, patch) {
            Ok(bytes) => PatchOutcome::Applied(bytes),
            Err(e) => PatchOutcome::FallbackToFull {
                reason: match e {
                    DeltaError::WrongBase => "wrong base".into(),
                    DeltaError::CorruptBase => "corrupt base".into(),
                    DeltaError::CorruptPatch => "corrupt patch".into(),
                    DeltaError::ResultMismatch => "result hash mismatch".into(),
                    DeltaError::UnsupportedFormat => "unsupported patch format".into(),
                    DeltaError::ApplyFailed => "patch application failed".into(),
                },
            },
        }
    }
}
