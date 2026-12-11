use serde::{Deserialize, Serialize};

/// Signed offline lease payload (canonical JSON before signing).
///
/// Private keys never appear here. Clients verify with published public keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaseClaims {
    pub lease_id: String,
    pub license_id: String,
    pub activation_id: String,
    pub product_code: String,
    pub device_id: String,
    pub issued_at: String,
    pub not_before: String,
    pub expires_at: String,
    pub features: Vec<String>,
    /// Independent of usage validity — max version / channel window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updates_until: Option<String>,
    #[serde(default)]
    pub allowed_channels: Vec<String>,
    pub signing_key_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedLease {
    pub claims: LeaseClaims,
    /// Base64url or hex Ed25519 signature over canonical claims JSON.
    pub signature: String,
    pub encoding: String,
}
