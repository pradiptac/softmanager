//! Licensing engine boundary.
//!
//! Intentionally empty of business rules in Phase 1. Phase 6 implements
//! perpetual/subscription/trial models, issuance, suspend/revoke, and
//! activation limits here — independent of Cloudflare Workers handlers.

use domain::ProductCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LicensingError {
    #[error("not implemented: licensing engine arrives in Phase 6")]
    NotImplemented,
}

/// Placeholder entry so the crate compiles and documents its future surface.
pub fn engine_ready_for(_product: &ProductCode) -> Result<(), LicensingError> {
    Err(LicensingError::NotImplemented)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_surface_is_stubbed() {
        let code = ProductCode("REMOTEDESK".into());
        assert!(matches!(
            engine_ready_for(&code),
            Err(LicensingError::NotImplemented)
        ));
    }
}
