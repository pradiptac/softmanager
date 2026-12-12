//! Update / release / artifact upload logic (binding-free).

mod manifest_sign;
mod release;
mod upload;

pub use manifest_sign::{sign_manifest, verify_manifest, ManifestError};
pub use release::{
    apply_action, assert_can_attach_file, assert_can_validate, can_mutate_files, client_visible,
    ReleaseAction, ReleaseError, ReleaseStatus,
};
pub use upload::{
    assert_authorize, assert_can_accept_bytes, build_object_key, decide_complete,
    sanitize_file_name, should_mark_orphaned, UploadError, UploadStatus, DEFAULT_UPLOAD_TTL_SECS,
    MAX_UPLOAD_BYTES,
};

use domain::ProductCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("not implemented: release selection arrives in Phase 11+")]
    NotImplemented,
    #[error(transparent)]
    Upload(#[from] UploadError),
}

pub fn update_core_ready_for(_product: &ProductCode) -> Result<(), UpdateError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_ready() {
        let code = ProductCode("REMOTEDESK".into());
        assert!(update_core_ready_for(&code).is_ok());
    }
}
