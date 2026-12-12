//! Entitlement evaluation (usage vs update rights).

use domain::EntityId;
use licensing_core::{
    usage_valid_after_updates_expire, LicenseStatus, LicenseType, UpdateEntitlementStatus,
    UsageStillValid,
};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EntitlementError {
    #[error("usage not entitled")]
    UsageDenied,
    #[error("updates not entitled")]
    UpdatesDenied,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntitlementSnapshot {
    pub license_id: EntityId,
    pub license_type: LicenseType,
    pub license_status: LicenseStatus,
    pub update_status: Option<UpdateEntitlementStatus>,
    pub updates_ended: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntitlementResult {
    pub usage_allowed: bool,
    pub updates_allowed: bool,
}

pub fn evaluate(snapshot: &EntitlementSnapshot) -> EntitlementResult {
    let usage_allowed =
        match usage_valid_after_updates_expire(snapshot.license_type, snapshot.license_status) {
            UsageStillValid::Yes => true,
            UsageStillValid::No => false,
            UsageStillValid::DependsOnLicenseExpiry => matches!(
                snapshot.license_status,
                LicenseStatus::Active | LicenseStatus::Renewed
            ),
        };

    let updates_allowed = matches!(
        snapshot.license_status,
        LicenseStatus::Active | LicenseStatus::Renewed
    ) && matches!(
        snapshot.update_status,
        Some(UpdateEntitlementStatus::Active)
    ) && !snapshot.updates_ended;

    EntitlementResult {
        usage_allowed,
        updates_allowed,
    }
}

/// Compatibility stub used by Phase 1 callers.
pub fn evaluate_ready_for(license_id: &EntityId) -> Result<(), EntitlementError> {
    let _ = license_id;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perpetual_keeps_usage_after_updates_end() {
        let snap = EntitlementSnapshot {
            license_id: EntityId("lic".into()),
            license_type: LicenseType::Perpetual,
            license_status: LicenseStatus::Active,
            update_status: Some(UpdateEntitlementStatus::Expired),
            updates_ended: true,
        };
        let r = evaluate(&snap);
        assert!(r.usage_allowed);
        assert!(!r.updates_allowed);
    }

    #[test]
    fn revoked_blocks_everything() {
        let snap = EntitlementSnapshot {
            license_id: EntityId("lic".into()),
            license_type: LicenseType::Subscription,
            license_status: LicenseStatus::Revoked,
            update_status: Some(UpdateEntitlementStatus::Active),
            updates_ended: false,
        };
        let r = evaluate(&snap);
        assert!(!r.usage_allowed);
        assert!(!r.updates_allowed);
    }
}
