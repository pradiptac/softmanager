//! Shared secret loading with fail-closed defaults for non-dev environments.
//!
//! Local/PoC may set `ALLOW_DEV_SECRET_FALLBACK=1` to use committed development
//! placeholders. Staging and production must never set that flag.

use worker::*;

/// Known-weak license-key pepper used only when `ALLOW_DEV_SECRET_FALLBACK=1`.
pub const DEFAULT_DEV_PEPPER: &str = "softmanager-dev-pepper-change-me";

pub fn allow_dev_secret_fallback(env: &Env) -> bool {
    env.var("ALLOW_DEV_SECRET_FALLBACK")
        .ok()
        .map(|v| v.to_string() == "1")
        .or_else(|| {
            env.secret("ALLOW_DEV_SECRET_FALLBACK")
                .ok()
                .map(|v| v.to_string() == "1")
        })
        .unwrap_or(false)
}

fn env_secret_or_var(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
}

/// License-key HMAC pepper. Fails closed unless a non-default secret is set
/// (or explicit `ALLOW_DEV_SECRET_FALLBACK=1` for local/PoC).
pub fn license_key_pepper(env: &Env) -> Result<Vec<u8>> {
    let allow = allow_dev_secret_fallback(env);
    match env_secret_or_var(env, "LICENSE_KEY_PEPPER") {
        Some(v) if !v.is_empty() && v != DEFAULT_DEV_PEPPER => Ok(v.into_bytes()),
        Some(v) if v == DEFAULT_DEV_PEPPER && allow => Ok(DEFAULT_DEV_PEPPER.as_bytes().to_vec()),
        None if allow => Ok(DEFAULT_DEV_PEPPER.as_bytes().to_vec()),
        Some(_) => Err(Error::RustError(
            "LICENSE_KEY_PEPPER must be set to a non-default secret (refusing weak pepper)".into(),
        )),
        None => Err(Error::RustError(
            "LICENSE_KEY_PEPPER secret is required".into(),
        )),
    }
}
