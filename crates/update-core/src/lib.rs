//! Update / release selection boundary.
//!
//! Manifest verification and channel eligibility are implemented in later
//! phases. Keep this crate free of R2/Worker bindings.

use domain::ProductCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("not implemented: update core arrives in Phases 12–14")]
    NotImplemented,
}

pub fn update_core_ready_for(_product: &ProductCode) -> Result<(), UpdateError> {
    Err(UpdateError::NotImplemented)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_surface_is_stubbed() {
        let code = ProductCode("REMOTEDESK".into());
        assert!(matches!(
            update_core_ready_for(&code),
            Err(UpdateError::NotImplemented)
        ));
    }
}
