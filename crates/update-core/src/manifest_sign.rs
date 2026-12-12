//! Sign/verify update manifests (canonical JSON + Ed25519).

use api_contracts::{SignedUpdateManifest, UpdateManifest};
use crypto_core::{canonical_json_bytes, verify, KeyPair};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("serialize failed")]
    Serialize,
    #[error("bad signature")]
    BadSignature,
    #[error("unknown key")]
    UnknownKey,
    #[error("encoding")]
    Encoding,
}

pub fn sign_manifest(
    keypair: &KeyPair,
    key_id: &str,
    mut manifest: UpdateManifest,
) -> Result<SignedUpdateManifest, ManifestError> {
    manifest.signing_key_id = key_id.into();
    let value = serde_json::to_value(&manifest).map_err(|_| ManifestError::Serialize)?;
    let msg = canonical_json_bytes(&value);
    let sig = keypair.sign(&msg);
    Ok(SignedUpdateManifest {
        manifest,
        signature: hex::encode(sig),
        encoding: "ed25519-hex".into(),
    })
}

pub fn verify_manifest(
    signed: &SignedUpdateManifest,
    public_key_hex: &str,
) -> Result<(), ManifestError> {
    if signed.encoding != "ed25519-hex" {
        return Err(ManifestError::Encoding);
    }
    let pk_bytes = hex::decode(public_key_hex).map_err(|_| ManifestError::UnknownKey)?;
    if pk_bytes.len() != 32 {
        return Err(ManifestError::UnknownKey);
    }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&pk_bytes);
    let sig_bytes = hex::decode(&signed.signature).map_err(|_| ManifestError::BadSignature)?;
    if sig_bytes.len() != 64 {
        return Err(ManifestError::BadSignature);
    }
    let mut sig = [0u8; 64];
    sig.copy_from_slice(&sig_bytes);
    let value = serde_json::to_value(&signed.manifest).map_err(|_| ManifestError::Serialize)?;
    let msg = canonical_json_bytes(&value);
    if !verify(&pk, &msg, &sig) {
        return Err(ManifestError::BadSignature);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use api_contracts::{UpdateManifest, UpdateManifestFile};
    use crypto_core::KeyPair;

    fn sample() -> UpdateManifest {
        UpdateManifest {
            product_code: "REMOTEDESK".into(),
            version: "1.0.0".into(),
            channel: "stable".into(),
            platform: "windows".into(),
            architecture: "x86_64".into(),
            release_id: "rel-1".into(),
            created_at: "1000".into(),
            files: vec![UpdateManifestFile {
                file_type: "full_installer".into(),
                file_name: "Setup.exe".into(),
                release_file_id: "rf-1".into(),
                sha256: "abc".into(),
                size: 10,
            }],
            delta: None,
            signing_key_id: "k".into(),
        }
    }

    #[test]
    fn sign_verify_and_tamper() {
        let kp = KeyPair::from_seed([5u8; 32]);
        let signed = sign_manifest(&kp, "k1", sample()).unwrap();
        verify_manifest(&signed, &kp.public_key_hex()).unwrap();
        let mut bad = signed.clone();
        bad.manifest.version = "9.9.9".into();
        assert_eq!(
            verify_manifest(&bad, &kp.public_key_hex()),
            Err(ManifestError::BadSignature)
        );
    }
}
