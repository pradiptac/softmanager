use thiserror::Error;

use crate::types::LicenseStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicenseTransition {
    Activate,
    Suspend,
    Resume,
    Revoke,
    Renew,
    Expire,
    Extend, // stays active/renewed; expiry moves — status may become Renewed
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TransitionError {
    #[error("illegal transition {from:?} --{transition:?}-->")]
    Illegal {
        from: LicenseStatus,
        transition: LicenseTransition,
    },
}

pub fn apply_transition(
    from: LicenseStatus,
    transition: LicenseTransition,
) -> Result<LicenseStatus, TransitionError> {
    let next = match (from, transition) {
        (LicenseStatus::Draft, LicenseTransition::Activate) => LicenseStatus::Active,
        (LicenseStatus::Active | LicenseStatus::Renewed, LicenseTransition::Suspend) => {
            LicenseStatus::Suspended
        }
        (LicenseStatus::Suspended, LicenseTransition::Resume) => LicenseStatus::Active,
        (
            LicenseStatus::Active
            | LicenseStatus::Suspended
            | LicenseStatus::Expired
            | LicenseStatus::Renewed
            | LicenseStatus::Draft,
            LicenseTransition::Revoke,
        ) => LicenseStatus::Revoked,
        (
            LicenseStatus::Active | LicenseStatus::Expired | LicenseStatus::Renewed,
            LicenseTransition::Renew,
        ) => LicenseStatus::Renewed,
        (LicenseStatus::Active | LicenseStatus::Renewed, LicenseTransition::Expire) => {
            LicenseStatus::Expired
        }
        (LicenseStatus::Active | LicenseStatus::Renewed, LicenseTransition::Extend) => {
            LicenseStatus::Renewed
        }
        _ => {
            return Err(TransitionError::Illegal { from, transition });
        }
    };
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suspend_resume_revoke() {
        assert_eq!(
            apply_transition(LicenseStatus::Active, LicenseTransition::Suspend).unwrap(),
            LicenseStatus::Suspended
        );
        assert_eq!(
            apply_transition(LicenseStatus::Suspended, LicenseTransition::Resume).unwrap(),
            LicenseStatus::Active
        );
        assert_eq!(
            apply_transition(LicenseStatus::Active, LicenseTransition::Revoke).unwrap(),
            LicenseStatus::Revoked
        );
        assert!(apply_transition(LicenseStatus::Revoked, LicenseTransition::Resume).is_err());
    }

    #[test]
    fn renew_from_expired() {
        assert_eq!(
            apply_transition(LicenseStatus::Expired, LicenseTransition::Renew).unwrap(),
            LicenseStatus::Renewed
        );
    }
}
