use api_contracts::DeviceInfo;
use crypto_core::sha256_hex;

/// Build a stable-ish device fingerprint hash from opaque local identifiers.
/// Callers should supply a durable device_id; fingerprint material is hashed.
pub fn device_info(
    device_id: impl Into<String>,
    fingerprint_material: &str,
    name: Option<String>,
    os: Option<String>,
    architecture: Option<String>,
) -> DeviceInfo {
    DeviceInfo {
        device_id: device_id.into(),
        fingerprint_hash: sha256_hex(fingerprint_material.as_bytes()),
        name,
        os,
        architecture,
    }
}
