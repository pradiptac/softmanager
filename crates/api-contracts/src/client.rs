use domain::ProductCode;
use serde::{Deserialize, Serialize};

use crate::lease::SignedLease;
use crate::manifest::UpdateManifestRef;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub device_id: String,
    pub fingerprint_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub architecture: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivateLicenseRequest {
    pub product_code: ProductCode,
    pub license_key: String,
    pub device: DeviceInfo,
    /// Registered customer email. Required when the license's customer has an email on file;
    /// must match that address (case-insensitive).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    /// Required for `user_limited` licenses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivateLicenseResponse {
    pub activation_id: String,
    pub license_id: String,
    pub product_code: ProductCode,
    pub status: String,
    pub lease: SignedLease,
    pub server_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_validation_after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidateLicenseRequest {
    pub activation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lease_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub application_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidateLicenseResponse {
    pub activation_id: String,
    pub status: String,
    pub lease: SignedLease,
    pub server_time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_validation_after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeactivateLicenseRequest {
    pub activation_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeactivateLicenseResponse {
    pub activation_id: String,
    pub status: String,
    pub already_deactivated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckRequest {
    pub product_code: ProductCode,
    pub activation_id: String,
    pub current_version: String,
    pub platform: String,
    pub architecture: String,
    #[serde(default = "default_channel")]
    pub channel: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_artifact_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
}

fn default_channel() -> String {
    "stable".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCheckResponse {
    pub update_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manifest: Option<UpdateManifestRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch_from_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mandatory: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_supported_version: Option<String>,
    pub server_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadAuthorizeRequest {
    pub activation_id: String,
    pub release_file_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadAuthorizeResponse {
    pub release_file_id: String,
    pub download_url: String,
    pub expires_at: String,
    pub sha256: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResultRequest {
    pub activation_id: String,
    pub release_id: String,
    pub result: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateResultResponse {
    pub accepted: bool,
}
