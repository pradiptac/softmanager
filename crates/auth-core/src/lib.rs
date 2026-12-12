//! Administrator authentication primitives (binding-free).
//!
//! Password hashing uses Argon2id. Session tokens are random and stored hashed.
//! MFA uses TOTP (RFC 6238, SHA-1, 30s, 6 digits) over a base32 secret.

mod mfa;
mod password;
mod permissions;
mod session;

pub use mfa::{generate_totp_secret, verify_totp, TotpError};
pub use password::{hash_password, validate_password_strength, verify_password, PasswordError};
pub use permissions::{has_permission, RoleCode, ROLE_PERMISSIONS};
pub use session::{hash_session_token, new_session_token, SessionError};

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error(transparent)]
    Password(#[from] PasswordError),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error(transparent)]
    Totp(#[from] TotpError),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("mfa required")]
    MfaRequired,
    #[error("rate limited")]
    RateLimited,
}
