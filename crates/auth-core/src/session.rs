use rand_core::{OsRng, RngCore};
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("session token generation failed")]
    Entropy,
}

/// Generate a high-entropy opaque session token (hex).
pub fn new_session_token() -> Result<String, SessionError> {
    let mut bytes = [0u8; 32];
    OsRng
        .try_fill_bytes(&mut bytes)
        .map_err(|_| SessionError::Entropy)?;
    Ok(hex::encode(bytes))
}

/// Store only SHA-256(token) in the database.
pub fn hash_session_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_are_unique_and_hashed() {
        let a = new_session_token().unwrap();
        let b = new_session_token().unwrap();
        assert_ne!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(hash_session_token(&a), a);
        assert_eq!(hash_session_token(&a), hash_session_token(&a));
    }
}
