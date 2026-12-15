//! Portable artifact upload session rules (no R2/Worker bindings).

use thiserror::Error;

/// Hard cap for Worker-proxied PUT (`/uploads/:id/content`).
pub const MAX_UPLOAD_BYTES: u64 = 100 * 1024 * 1024;
/// Cap for direct-to-R2 presigned PUT (browser → R2).
pub const MAX_PRESIGNED_UPLOAD_BYTES: u64 = 5 * 1024 * 1024 * 1024;
pub const DEFAULT_UPLOAD_TTL_SECS: i64 = 15 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UploadStatus {
    Pending,
    Uploaded,
    Verified,
    Failed,
    Expired,
    Orphaned,
}

impl UploadStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Uploaded => "uploaded",
            Self::Verified => "verified",
            Self::Failed => "failed",
            Self::Expired => "expired",
            Self::Orphaned => "orphaned",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "uploaded" => Some(Self::Uploaded),
            "verified" => Some(Self::Verified),
            "failed" => Some(Self::Failed),
            "expired" => Some(Self::Expired),
            "orphaned" => Some(Self::Orphaned),
            _ => None,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UploadError {
    #[error("unsafe file name")]
    UnsafeFileName,
    #[error("content type not allowed")]
    BadContentType,
    #[error("size exceeds limit")]
    TooLarge,
    #[error("upload not pending")]
    NotPending,
    #[error("upload authorization expired")]
    Expired,
    #[error("object missing")]
    MissingObject,
    #[error("size mismatch")]
    SizeMismatch,
    #[error("checksum mismatch")]
    ChecksumMismatch,
    #[error("duplicate completion")]
    DuplicateComplete,
}

/// Reject path traversal and odd characters; keep basename only.
pub fn sanitize_file_name(raw: &str) -> Result<String, UploadError> {
    let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw).trim();
    if base.is_empty() || base == "." || base == ".." {
        return Err(UploadError::UnsafeFileName);
    }
    if !base
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    {
        return Err(UploadError::UnsafeFileName);
    }
    if base.starts_with('.') {
        return Err(UploadError::UnsafeFileName);
    }
    Ok(base.to_string())
}

pub fn allow_content_type(ct: &str) -> bool {
    let ct = ct.trim().to_ascii_lowercase();
    matches!(
        ct.as_str(),
        "application/octet-stream"
            | "application/zip"
            | "application/x-msdownload"
            | "application/vnd.microsoft.portable-executable"
            | "application/x-elf"
            | "application/gzip"
            | "application/x-tar"
    ) || ct.starts_with("application/")
}

pub fn build_object_key(product_code: &str, upload_id: &str, file_name: &str) -> String {
    format!(
        "artifacts/{}/{}/{}",
        product_code.trim().to_ascii_uppercase(),
        upload_id,
        file_name
    )
}

pub fn assert_authorize(
    file_name: &str,
    content_type: &str,
    expected_size: Option<u64>,
) -> Result<String, UploadError> {
    assert_authorize_with_limit(file_name, content_type, expected_size, MAX_UPLOAD_BYTES)
}

pub fn assert_authorize_with_limit(
    file_name: &str,
    content_type: &str,
    expected_size: Option<u64>,
    max_bytes: u64,
) -> Result<String, UploadError> {
    let safe = sanitize_file_name(file_name)?;
    if !allow_content_type(content_type) {
        return Err(UploadError::BadContentType);
    }
    if let Some(sz) = expected_size {
        if sz > max_bytes {
            return Err(UploadError::TooLarge);
        }
    }
    Ok(safe)
}

pub fn assert_can_accept_bytes(
    status: UploadStatus,
    now_ms: i64,
    expires_at_ms: i64,
) -> Result<(), UploadError> {
    if status != UploadStatus::Pending {
        return Err(UploadError::NotPending);
    }
    if now_ms > expires_at_ms {
        return Err(UploadError::Expired);
    }
    Ok(())
}

/// Decide verification outcome when completing an upload.
pub fn decide_complete(
    status: UploadStatus,
    object_exists: bool,
    actual_size: Option<u64>,
    expected_size: Option<u64>,
    actual_sha256: Option<&str>,
    expected_sha256: Option<&str>,
) -> Result<UploadStatus, UploadError> {
    match status {
        UploadStatus::Verified => return Err(UploadError::DuplicateComplete),
        UploadStatus::Pending | UploadStatus::Uploaded => {}
        UploadStatus::Failed | UploadStatus::Expired | UploadStatus::Orphaned => {
            return Err(UploadError::NotPending);
        }
    }
    if !object_exists {
        return Err(UploadError::MissingObject);
    }
    if let (Some(exp), Some(act)) = (expected_size, actual_size) {
        if exp != act {
            return Err(UploadError::SizeMismatch);
        }
    }
    if let (Some(exp), Some(act)) = (expected_sha256, actual_sha256) {
        if !exp.eq_ignore_ascii_case(act) {
            return Err(UploadError::ChecksumMismatch);
        }
    }
    Ok(UploadStatus::Verified)
}

/// Pending uploads past expiry become orphaned for cleanup.
pub fn should_mark_orphaned(status: UploadStatus, now_ms: i64, expires_at_ms: i64) -> bool {
    matches!(status, UploadStatus::Pending | UploadStatus::Uploaded) && now_ms > expires_at_ms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_names() {
        assert!(sanitize_file_name("../x.exe").is_ok()); // basename only → x.exe
        assert_eq!(sanitize_file_name("../x.exe").unwrap(), "x.exe");
        assert!(sanitize_file_name("a/b").is_ok());
        assert_eq!(sanitize_file_name("a/b").unwrap(), "b");
        assert!(sanitize_file_name("bad name.exe").is_err());
        assert!(sanitize_file_name(".hidden").is_err());
    }

    #[test]
    fn unauthorized_large_size() {
        assert_eq!(
            assert_authorize(
                "a.bin",
                "application/octet-stream",
                Some(MAX_UPLOAD_BYTES + 1)
            ),
            Err(UploadError::TooLarge)
        );
        assert!(assert_authorize_with_limit(
            "LANDrop.exe",
            "application/octet-stream",
            Some(MAX_UPLOAD_BYTES + 1),
            MAX_PRESIGNED_UPLOAD_BYTES,
        )
        .is_ok());
    }

    #[test]
    fn expired_cannot_accept() {
        assert_eq!(
            assert_can_accept_bytes(UploadStatus::Pending, 200, 100),
            Err(UploadError::Expired)
        );
    }

    #[test]
    fn missing_object_fails_complete() {
        assert_eq!(
            decide_complete(UploadStatus::Pending, false, None, None, None, None),
            Err(UploadError::MissingObject)
        );
    }

    #[test]
    fn size_and_checksum_mismatch() {
        assert_eq!(
            decide_complete(UploadStatus::Pending, true, Some(10), Some(11), None, None),
            Err(UploadError::SizeMismatch)
        );
        assert_eq!(
            decide_complete(
                UploadStatus::Pending,
                true,
                Some(10),
                Some(10),
                Some("aa"),
                Some("bb")
            ),
            Err(UploadError::ChecksumMismatch)
        );
    }

    #[test]
    fn duplicate_complete_rejected() {
        assert_eq!(
            decide_complete(
                UploadStatus::Verified,
                true,
                Some(1),
                Some(1),
                Some("a"),
                Some("a")
            ),
            Err(UploadError::DuplicateComplete)
        );
    }

    #[test]
    fn wrong_object_key_is_server_generated() {
        let key = build_object_key("RemoteDesk", "uid-1", "Setup.exe");
        assert_eq!(key, "artifacts/REMOTEDESK/uid-1/Setup.exe");
    }

    #[test]
    fn orphan_cleanup_flag() {
        assert!(should_mark_orphaned(UploadStatus::Pending, 200, 100));
        assert!(!should_mark_orphaned(UploadStatus::Verified, 200, 100));
    }
}
