//! Update / release / artifact upload logic (binding-free).

mod delivery;
mod delta;
mod manifest_sign;
mod release;
mod upload;

pub use delivery::{
    assert_download_allowed, assert_not_arbitrary_key, channel_allowed, compare_versions,
    in_rollout, rollout_bucket, select_release, CandidateRelease, DeliveryError, EligibilityInput,
    DEFAULT_DOWNLOAD_TTL_SECS, MAX_DOWNLOAD_PROXY_BYTES,
};
pub use delta::{
    apply_patch, can_use_delta, generate_patch, DeltaError, PatchMeta, PATCH_FORMAT,
    PATCH_FORMAT_VERSION,
};
pub use manifest_sign::{sign_manifest, verify_manifest, ManifestError};
pub use release::{
    apply_action, assert_can_attach_file, assert_can_validate, can_mutate_files, client_visible,
    ReleaseAction, ReleaseError, ReleaseStatus,
};
pub use upload::{
    assert_authorize, assert_authorize_with_limit, assert_can_accept_bytes, build_object_key,
    decide_complete, sanitize_file_name, should_mark_orphaned, UploadError, UploadStatus,
    DEFAULT_UPLOAD_TTL_SECS, MAX_PRESIGNED_UPLOAD_BYTES, MAX_UPLOAD_BYTES,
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
