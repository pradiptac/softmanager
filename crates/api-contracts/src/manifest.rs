use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifestRef {
    pub object_key: String,
    pub sha256: String,
    pub signature: String,
    pub signing_key_id: String,
}

/// Signed update manifest body (canonical JSON before signing).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub product_code: String,
    pub version: String,
    pub channel: String,
    pub platform: String,
    pub architecture: String,
    pub release_id: String,
    pub created_at: String,
    pub files: Vec<UpdateManifestFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<UpdateManifestDelta>,
    pub signing_key_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifestFile {
    pub file_type: String,
    pub file_name: String,
    pub release_file_id: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifestDelta {
    pub from_version: String,
    pub patch_format: String,
    pub base_artifact_hash: String,
    pub result_artifact_hash: String,
    pub release_file_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedUpdateManifest {
    pub manifest: UpdateManifest,
    pub signature: String,
    pub encoding: String,
}
