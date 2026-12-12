use serde::{Deserialize, Serialize};

/// Current Softmanager offline lease schema version.
pub const LEASE_SCHEMA_VERSION: &str = "1";

/// Default issuer claim for leases minted by the Softmanager control plane.
pub const LEASE_ISSUER: &str = "softmanager";

/// Signed offline lease payload (canonical JSON before signing).
///
/// Private keys never appear here. Clients verify with published public keys.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaseClaims {
    pub schema_version: String,
    pub issuer: String,
    /// Product audience — must match the activated product code.
    pub audience: String,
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
    /// Hex-encoded Ed25519 signature over canonical claims JSON.
    pub signature: String,
    /// `ed25519-hex` for production signatures.
    pub encoding: String,
}

impl LeaseClaims {
    #[allow(clippy::too_many_arguments)]
    pub fn new_v1(
        lease_id: impl Into<String>,
        license_id: impl Into<String>,
        activation_id: impl Into<String>,
        product_code: impl Into<String>,
        device_id: impl Into<String>,
        issued_at: impl Into<String>,
        not_before: impl Into<String>,
        expires_at: impl Into<String>,
        signing_key_id: impl Into<String>,
    ) -> Self {
        let product_code = product_code.into();
        Self {
            schema_version: LEASE_SCHEMA_VERSION.into(),
            issuer: LEASE_ISSUER.into(),
            audience: product_code.clone(),
            lease_id: lease_id.into(),
            license_id: license_id.into(),
            activation_id: activation_id.into(),
            product_code,
            device_id: device_id.into(),
            issued_at: issued_at.into(),
            not_before: not_before.into(),
            expires_at: expires_at.into(),
            features: vec![],
            updates_until: None,
            allowed_channels: vec!["stable".into()],
            signing_key_id: signing_key_id.into(),
        }
    }
}
