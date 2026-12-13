//! Portable licensing engine.
//!
//! Key rules:
//! - Never store plaintext license keys; store HMAC-SHA256 verifiers with a server pepper.
//! - Usage rights and update rights are independent.
//! - A perpetual (or lifetime-usage) license remains usable after update entitlement expiry
//!   unless the license itself is suspended/revoked.

mod activation;
mod keys;
mod lease;
mod status;
mod time;
mod types;

pub use activation::{
    decide_activation, license_allows_activation, license_allows_activation_with_grace,
    seat_overflow, ActivationDecision, ActivationError,
};
pub use keys::{
    generate_license_key, hash_license_key, hint_from_key, verify_license_key, KeyError,
};
pub use lease::{sign_lease, verify_lease, LeaseError};
pub use status::{apply_transition, LicenseTransition, TransitionError};
pub use time::parse_instant_ms;
pub use types::{
    LicenseStatus, LicenseType, UpdateEntitlementStatus, UsageStillValid, ISSUE_KEY_ALPHABET,
};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum LicensingError {
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error(transparent)]
    Transition(#[from] TransitionError),
    #[error("invalid license type: {0}")]
    InvalidType(String),
    #[error("invalid license status: {0}")]
    InvalidStatus(String),
}

/// After update entitlement ends, may the customer still *use* the software?
pub fn usage_valid_after_updates_expire(
    license_type: LicenseType,
    license_status: LicenseStatus,
) -> UsageStillValid {
    if !matches!(
        license_status,
        LicenseStatus::Active | LicenseStatus::Renewed
    ) {
        return UsageStillValid::No;
    }
    match license_type {
        LicenseType::Perpetual | LicenseType::LifetimeUsageExpiringUpdates => UsageStillValid::Yes,
        LicenseType::Subscription | LicenseType::Trial => UsageStillValid::DependsOnLicenseExpiry,
        LicenseType::DeviceLimited | LicenseType::UserLimited | LicenseType::Concurrent => {
            UsageStillValid::DependsOnLicenseExpiry
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perpetual_usage_survives_update_expiry() {
        assert_eq!(
            usage_valid_after_updates_expire(LicenseType::Perpetual, LicenseStatus::Active),
            UsageStillValid::Yes
        );
        assert_eq!(
            usage_valid_after_updates_expire(
                LicenseType::LifetimeUsageExpiringUpdates,
                LicenseStatus::Active
            ),
            UsageStillValid::Yes
        );
        assert_eq!(
            usage_valid_after_updates_expire(LicenseType::Subscription, LicenseStatus::Active),
            UsageStillValid::DependsOnLicenseExpiry
        );
        assert_eq!(
            usage_valid_after_updates_expire(LicenseType::Perpetual, LicenseStatus::Revoked),
            UsageStillValid::No
        );
    }

    #[test]
    fn key_round_trip_with_pepper() {
        let pepper = b"dev-pepper-not-for-prod";
        let key = generate_license_key("RD").unwrap();
        let hash = keys::hash_license_key(pepper, &key);
        assert!(verify_license_key(pepper, &key, &hash));
        assert!(!verify_license_key(pepper, "WRONG", &hash));
        assert!(hint_from_key(&key).contains("****"));
    }
}
