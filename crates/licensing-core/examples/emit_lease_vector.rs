//! Emit a shared signed lease test vector (deterministic seed).
use api_contracts::LeaseClaims;
use crypto_core::KeyPair;
use licensing_core::sign_lease;

fn main() {
    let kp = KeyPair::from_seed([0x01u8; 32]);
    let mut claims: LeaseClaims =
        serde_json::from_str(include_str!("../../../sdks/shared-test-vectors/lease_claims.json"))
            .expect("claims");
    claims.signing_key_id = "lease-signing-dev-1".into();
    let lease = sign_lease(&kp, "lease-signing-dev-1", claims).unwrap();
    println!("{}", serde_json::to_string_pretty(&lease).unwrap());
    eprintln!("public_key={}", kp.public_key_hex());
}
