//! Device activation seat decisions (portable, storage-agnostic).
//!
//! Handlers supply counts from D1; this module decides outcomes so seat races
//! can be unit-tested without Workers.

use thiserror::Error;

use crate::types::{LicenseStatus, LicenseType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationDecision {
    /// Same device already holds an active seat — refresh metadata, return existing.
    IdempotentReactivate,
    /// Reactivate a previously deactivated row for this device (consumes a seat again).
    ReactivateDeactivated,
    /// Allocate a new active seat.
    AllocateNew,
    /// Active seats already at or above the limit.
    LimitReached,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ActivationError {
    #[error("license is not activatable in status {0:?}")]
    NotActivatable(LicenseStatus),
    #[error("license has not started yet")]
    NotStarted,
    #[error("license has expired")]
    Expired,
    #[error("activation limit reached")]
    LimitReached,
}

/// Whether the license may grant usage on a device right now.
pub fn license_allows_activation(
    status: LicenseStatus,
    license_type: LicenseType,
    now_ms: i64,
    starts_at_ms: Option<i64>,
    expires_at_ms: Option<i64>,
) -> Result<(), ActivationError> {
    license_allows_activation_with_grace(
        status,
        license_type,
        now_ms,
        starts_at_ms,
        expires_at_ms,
        0,
    )
}

/// Same as [`license_allows_activation`] with a usage grace window after `expires_at`.
pub fn license_allows_activation_with_grace(
    status: LicenseStatus,
    license_type: LicenseType,
    now_ms: i64,
    starts_at_ms: Option<i64>,
    expires_at_ms: Option<i64>,
    grace_ms: i64,
) -> Result<(), ActivationError> {
    match status {
        LicenseStatus::Active | LicenseStatus::Renewed => {}
        other => return Err(ActivationError::NotActivatable(other)),
    }
    if let Some(starts) = starts_at_ms {
        if now_ms < starts {
            return Err(ActivationError::NotStarted);
        }
    }
    // Perpetual / lifetime usage ignore expires_at for usage; subscription/trial respect it.
    let expiry_matters = !matches!(
        license_type,
        LicenseType::Perpetual | LicenseType::LifetimeUsageExpiringUpdates
    );
    if expiry_matters {
        if let Some(exp) = expires_at_ms {
            if now_ms > exp.saturating_add(grace_ms.max(0)) {
                return Err(ActivationError::Expired);
            }
        }
    }
    Ok(())
}

/// Decide how to handle an activation attempt given current seat occupancy.
///
/// `active_count` must exclude the current device when `device_has_active` is true
/// (i.e. count of *other* active devices), OR include it — we take the inclusive
/// total and branch on flags.
pub fn decide_activation(
    activation_limit: Option<i64>,
    active_count: i64,
    device_has_active: bool,
    device_has_deactivated: bool,
) -> ActivationDecision {
    if device_has_active {
        return ActivationDecision::IdempotentReactivate;
    }
    let limit = activation_limit.unwrap_or(i64::MAX);
    if active_count >= limit {
        return ActivationDecision::LimitReached;
    }
    if device_has_deactivated {
        return ActivationDecision::ReactivateDeactivated;
    }
    ActivationDecision::AllocateNew
}

/// Pure check used after a conditional insert race: if two writers both saw
/// `active_count == limit - 1`, only one should win. Callers that observe
/// `active_count > limit` after insert must roll back / deactivate the loser.
pub fn seat_overflow(activation_limit: Option<i64>, active_count_after: i64) -> bool {
    match activation_limit {
        Some(limit) => active_count_after > limit,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotent_when_device_already_active() {
        assert_eq!(
            decide_activation(Some(1), 1, true, false),
            ActivationDecision::IdempotentReactivate
        );
    }

    #[test]
    fn last_seat_allocates() {
        assert_eq!(
            decide_activation(Some(2), 1, false, false),
            ActivationDecision::AllocateNew
        );
    }

    #[test]
    fn simultaneous_last_seat_loser_detected() {
        // Both saw count=1, limit=2, both inserted → count=3 overflow for limit=2
        assert!(seat_overflow(Some(2), 3));
        assert!(!seat_overflow(Some(2), 2));
    }

    #[test]
    fn limit_blocks_new_device() {
        assert_eq!(
            decide_activation(Some(1), 1, false, false),
            ActivationDecision::LimitReached
        );
    }

    #[test]
    fn suspended_cannot_activate() {
        assert_eq!(
            license_allows_activation(
                LicenseStatus::Suspended,
                LicenseType::Subscription,
                100,
                Some(0),
                Some(200)
            ),
            Err(ActivationError::NotActivatable(LicenseStatus::Suspended))
        );
    }

    #[test]
    fn perpetual_ignores_expiry_for_usage() {
        assert!(license_allows_activation(
            LicenseStatus::Active,
            LicenseType::Perpetual,
            500,
            Some(0),
            Some(100)
        )
        .is_ok());
    }

    #[test]
    fn subscription_respects_expiry() {
        assert_eq!(
            license_allows_activation(
                LicenseStatus::Active,
                LicenseType::Subscription,
                500,
                Some(0),
                Some(100)
            ),
            Err(ActivationError::Expired)
        );
    }

    #[test]
    fn grace_extends_subscription_usage() {
        assert!(license_allows_activation_with_grace(
            LicenseStatus::Active,
            LicenseType::Subscription,
            150,
            Some(0),
            Some(100),
            100
        )
        .is_ok());
        assert_eq!(
            license_allows_activation_with_grace(
                LicenseStatus::Active,
                LicenseType::Subscription,
                250,
                Some(0),
                Some(100),
                100
            ),
            Err(ActivationError::Expired)
        );
    }

    #[test]
    fn reactivate_deactivated_when_seat_free() {
        assert_eq!(
            decide_activation(Some(2), 1, false, true),
            ActivationDecision::ReactivateDeactivated
        );
    }

    #[test]
    fn issue_from_plan_request_overrides_plan_seats() {
        let plan_seats = Some(5i32);
        let request = Some(2i32);
        assert_eq!(request.or(plan_seats), Some(2));
        assert_eq!(None.or(plan_seats), Some(5));
    }
}
