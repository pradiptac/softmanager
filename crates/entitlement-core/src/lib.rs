//! Entitlement evaluation boundary.
//!
//! Usage rights and update rights are separate. Evaluation logic lands in
//! Phases 6–7; this crate exists so handlers depend on a stable module path.

use domain::EntityId;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EntitlementError {
    #[error("not implemented: entitlement evaluation arrives in Phases 6–7")]
    NotImplemented,
}

pub fn evaluate_ready_for(_license_id: &EntityId) -> Result<(), EntitlementError> {
    Err(EntitlementError::NotImplemented)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_surface_is_stubbed() {
        let id = EntityId("00000000-0000-0000-0000-000000000000".into());
        assert!(matches!(
            evaluate_ready_for(&id),
            Err(EntitlementError::NotImplemented)
        ));
    }
}
