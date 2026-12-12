use api_contracts::SignedLease;
use crypto_core::KeyPair;
use licensing_core::verify_lease;
use rust_sdk::entitlements;
use std::fs;
use std::path::PathBuf;

#[test]
fn signed_lease_vector_verifies_and_exposes_entitlements() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let raw =
        fs::read_to_string(root.join("../../sdks/shared-test-vectors/signed_lease_ed25519.json"))
            .unwrap();
    let lease: SignedLease = serde_json::from_str(&raw).unwrap();
    let kp = KeyPair::from_seed([0x01u8; 32]);
    verify_lease(
        &lease,
        &kp.public_key_hex(),
        2000,
        Some("stable-client-generated-id"),
        Some("REMOTEDESK"),
    )
    .unwrap();
    let ents = entitlements::from_lease(&lease);
    assert!(ents.features.iter().any(|f| f == "feature.remote_access"));
    assert_eq!(ents.allowed_channels, vec!["stable"]);
}
