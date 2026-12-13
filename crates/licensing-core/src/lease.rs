//! Offline lease signing and verification (Ed25519 over canonical JSON).

use api_contracts::{LeaseClaims, SignedLease, LEASE_ISSUER, LEASE_SCHEMA_VERSION};
use crypto_core::{canonical_json_bytes, verify, KeyPair};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LeaseError {
    #[error("unsupported schema version")]
    Schema,
    #[error("unknown signing key id")]
    UnknownKey,
    #[error("invalid signature encoding")]
    Encoding,
    #[error("signature verification failed")]
    BadSignature,
    #[error("lease not yet valid")]
    NotBefore,
    #[error("lease expired")]
    Expired,
    #[error("device mismatch")]
    WrongDevice,
    #[error("product/audience mismatch")]
    WrongProduct,
    #[error("issuer mismatch")]
    WrongIssuer,
    #[error("serialization failed")]
    Serialize,
}

pub fn sign_lease(
    keypair: &KeyPair,
    key_id: &str,
    mut claims: LeaseClaims,
) -> Result<SignedLease, LeaseError> {
    claims.signing_key_id = key_id.into();
    if claims.schema_version.is_empty() {
        claims.schema_version = LEASE_SCHEMA_VERSION.into();
    }
    if claims.issuer.is_empty() {
        claims.issuer = LEASE_ISSUER.into();
    }
    if claims.audience.is_empty() {
        claims.audience = claims.product_code.clone();
    }
    let value = serde_json::to_value(&claims).map_err(|_| LeaseError::Serialize)?;
    let msg = canonical_json_bytes(&value);
    let sig = keypair.sign(&msg);
    Ok(SignedLease {
        claims,
        signature: hex::encode(sig),
        encoding: "ed25519-hex".into(),
    })
}

pub fn verify_lease(
    lease: &SignedLease,
    public_key_hex: &str,
    now_ms: i64,
    expected_device_id: Option<&str>,
    expected_product_code: Option<&str>,
) -> Result<(), LeaseError> {
    if lease.claims.schema_version != LEASE_SCHEMA_VERSION {
        return Err(LeaseError::Schema);
    }
    if lease.claims.issuer != LEASE_ISSUER {
        return Err(LeaseError::WrongIssuer);
    }
    if lease.encoding != "ed25519-hex" {
        return Err(LeaseError::Encoding);
    }
    if let Some(device) = expected_device_id {
        if lease.claims.device_id != device {
            return Err(LeaseError::WrongDevice);
        }
    }
    if let Some(product) = expected_product_code {
        if lease.claims.product_code != product || lease.claims.audience != product {
            return Err(LeaseError::WrongProduct);
        }
    }

    let not_before = parse_ms(&lease.claims.not_before).unwrap_or(0);
    let expires = parse_ms(&lease.claims.expires_at).unwrap_or(i64::MAX);
    if now_ms < not_before {
        return Err(LeaseError::NotBefore);
    }
    if now_ms > expires {
        return Err(LeaseError::Expired);
    }

    let pk_bytes = hex::decode(public_key_hex).map_err(|_| LeaseError::UnknownKey)?;
    if pk_bytes.len() != 32 {
        return Err(LeaseError::UnknownKey);
    }
    let mut pk = [0u8; 32];
    pk.copy_from_slice(&pk_bytes);

    let sig_bytes = hex::decode(&lease.signature).map_err(|_| LeaseError::BadSignature)?;
    if sig_bytes.len() != 64 {
        return Err(LeaseError::BadSignature);
    }
    let mut sig = [0u8; 64];
    sig.copy_from_slice(&sig_bytes);

    let value = serde_json::to_value(&lease.claims).map_err(|_| LeaseError::Serialize)?;
    let msg = canonical_json_bytes(&value);
    if !verify(&pk, &msg, &sig) {
        return Err(LeaseError::BadSignature);
    }
    Ok(())
}

fn parse_ms(raw: &str) -> Option<i64> {
    crate::parse_instant_ms(raw)
}

#[cfg(test)]
mod tests {
    use super::*;
    use api_contracts::LeaseClaims;
    use crypto_core::KeyPair;

    fn sample_claims() -> LeaseClaims {
        LeaseClaims::new_v1(
            "lease-1",
            "license-1",
            "activation-1",
            "REMOTEDESK",
            "device-1",
            "1000",
            "1000",
            "5000",
            "key-1",
        )
    }

    #[test]
    fn sign_and_verify_round_trip() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        assert_eq!(lease.encoding, "ed25519-hex");
        verify_lease(
            &lease,
            &kp.public_key_hex(),
            2000,
            Some("device-1"),
            Some("REMOTEDESK"),
        )
        .unwrap();
    }

    #[test]
    fn rejects_tampered_claims() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let mut lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        lease.claims.device_id = "other".into();
        assert_eq!(
            verify_lease(&lease, &kp.public_key_hex(), 2000, None, None),
            Err(LeaseError::BadSignature)
        );
    }

    #[test]
    fn rejects_wrong_device() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        assert_eq!(
            verify_lease(
                &lease,
                &kp.public_key_hex(),
                2000,
                Some("device-2"),
                Some("REMOTEDESK")
            ),
            Err(LeaseError::WrongDevice)
        );
    }

    #[test]
    fn rejects_wrong_product() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        assert_eq!(
            verify_lease(
                &lease,
                &kp.public_key_hex(),
                2000,
                Some("device-1"),
                Some("LEADDESK")
            ),
            Err(LeaseError::WrongProduct)
        );
    }

    #[test]
    fn rejects_expired() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        assert_eq!(
            verify_lease(&lease, &kp.public_key_hex(), 9000, None, None),
            Err(LeaseError::Expired)
        );
    }

    #[test]
    fn rejects_unknown_key_material() {
        let kp = KeyPair::from_seed([9u8; 32]);
        let lease = sign_lease(&kp, "key-1", sample_claims()).unwrap();
        let other = KeyPair::from_seed([1u8; 32]);
        assert_eq!(
            verify_lease(&lease, &other.public_key_hex(), 2000, None, None),
            Err(LeaseError::BadSignature)
        );
    }

    #[test]
    fn rotation_old_signature_still_verifies_with_old_key() {
        let old = KeyPair::from_seed([2u8; 32]);
        let new = KeyPair::from_seed([3u8; 32]);
        let lease = sign_lease(&old, "key-old", sample_claims()).unwrap();
        verify_lease(&lease, &old.public_key_hex(), 2000, None, None).unwrap();
        assert!(verify_lease(&lease, &new.public_key_hex(), 2000, None, None).is_err());
    }

    #[test]
    fn shared_signed_vector_verifies() {
        let raw = include_str!("../../../sdks/shared-test-vectors/signed_lease_ed25519.json");
        let lease: SignedLease = serde_json::from_str(raw).unwrap();
        let kp = KeyPair::from_seed([0x01u8; 32]);
        verify_lease(
            &lease,
            &kp.public_key_hex(),
            2000,
            Some("stable-client-generated-id"),
            Some("REMOTEDESK"),
        )
        .unwrap();
    }
}
