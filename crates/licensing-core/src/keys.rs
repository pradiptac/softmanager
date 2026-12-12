use hmac::{Hmac, Mac};
use rand_core::{OsRng, RngCore};
use sha2::Sha256;
use thiserror::Error;

use crate::types::ISSUE_KEY_ALPHABET;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Error)]
pub enum KeyError {
    #[error("license key entropy failed")]
    Entropy,
    #[error("invalid pepper")]
    Pepper,
}

/// Generate a human-typable license key: `PREFIX-XXXX-XXXX-XXXX-XXXX`.
pub fn generate_license_key(prefix: &str) -> Result<String, KeyError> {
    let prefix = prefix
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(8)
        .collect::<String>()
        .to_ascii_uppercase();
    let prefix = if prefix.is_empty() {
        "LIC".to_string()
    } else {
        prefix
    };

    let mut groups = Vec::with_capacity(4);
    for _ in 0..4 {
        let mut buf = [0u8; 4];
        OsRng
            .try_fill_bytes(&mut buf)
            .map_err(|_| KeyError::Entropy)?;
        let group: String = buf
            .iter()
            .map(|b| ISSUE_KEY_ALPHABET[(*b as usize) % ISSUE_KEY_ALPHABET.len()] as char)
            .collect();
        groups.push(group);
    }
    Ok(format!(
        "{prefix}-{}-{}-{}-{}",
        groups[0], groups[1], groups[2], groups[3]
    ))
}

pub fn hint_from_key(key: &str) -> String {
    let parts: Vec<&str> = key.split('-').collect();
    if parts.len() >= 2 {
        format!("{}-****-****", parts[0])
    } else if key.len() > 4 {
        format!("{}****", &key[..2])
    } else {
        "****".into()
    }
}

/// Keyed verifier: hex(HMAC-SHA256(pepper, normalized_key)).
pub fn hash_license_key(pepper: &[u8], license_key: &str) -> String {
    let normalized = license_key.trim().to_ascii_uppercase();
    let mut mac = HmacSha256::new_from_slice(pepper).expect("HMAC key length");
    mac.update(normalized.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

pub fn verify_license_key(pepper: &[u8], license_key: &str, expected_hash: &str) -> bool {
    let actual = hash_license_key(pepper, license_key);
    // Constant-time-ish compare via subtle would be better; lengths equal for hex hmac.
    if actual.len() != expected_hash.len() {
        return false;
    }
    actual
        .as_bytes()
        .iter()
        .zip(expected_hash.as_bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}
