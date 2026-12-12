use hmac::{Hmac, Mac};
use rand_core::{OsRng, RngCore};
use sha1::Sha1;
use thiserror::Error;

type HmacSha1 = Hmac<Sha1>;

#[derive(Debug, Error)]
pub enum TotpError {
    #[error("invalid totp secret")]
    Secret,
    #[error("invalid totp code")]
    Code,
}

const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";

/// Generate a 20-byte secret encoded as base32 (no padding).
pub fn generate_totp_secret() -> String {
    let mut raw = [0u8; 20];
    OsRng.fill_bytes(&mut raw);
    base32_encode(&raw)
}

pub fn verify_totp(
    secret_base32: &str,
    code: &str,
    unix_time_secs: u64,
) -> Result<bool, TotpError> {
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err(TotpError::Code);
    }
    let secret = base32_decode(secret_base32).map_err(|_| TotpError::Secret)?;
    let timestep = unix_time_secs / 30;
    for skew in [-1_i64, 0, 1] {
        let step = (timestep as i64 + skew) as u64;
        if totp_code(&secret, step) == code {
            return Ok(true);
        }
    }
    Ok(false)
}

fn totp_code(secret: &[u8], timestep: u64) -> String {
    let mut mac = HmacSha1::new_from_slice(secret).expect("hmac key");
    mac.update(&timestep.to_be_bytes());
    let result = mac.finalize().into_bytes();
    let offset = (result[19] & 0x0f) as usize;
    let bin = ((u32::from(result[offset]) & 0x7f) << 24)
        | (u32::from(result[offset + 1]) << 16)
        | (u32::from(result[offset + 2]) << 8)
        | u32::from(result[offset + 3]);
    format!("{:06}", bin % 1_000_000)
}

fn base32_encode(data: &[u8]) -> String {
    let mut bits: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut out = String::new();
    for &b in data {
        bits = (bits << 8) | u32::from(b);
        bit_count += 8;
        while bit_count >= 5 {
            bit_count -= 5;
            let idx = ((bits >> bit_count) & 0x1f) as usize;
            out.push(ALPHABET[idx] as char);
        }
    }
    if bit_count > 0 {
        let idx = ((bits << (5 - bit_count)) & 0x1f) as usize;
        out.push(ALPHABET[idx] as char);
    }
    out
}

fn base32_decode(input: &str) -> Result<Vec<u8>, ()> {
    let mut bits: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut out = Vec::new();
    for c in input.chars() {
        let up = c.to_ascii_uppercase();
        let val = ALPHABET.iter().position(|&a| a == up as u8).ok_or(())? as u32;
        bits = (bits << 5) | val;
        bit_count += 5;
        if bit_count >= 8 {
            bit_count -= 8;
            out.push(((bits >> bit_count) & 0xff) as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totp_accepts_current_window() {
        let secret = generate_totp_secret();
        let now = 1_700_000_000u64;
        let code = totp_code(&base32_decode(&secret).unwrap(), now / 30);
        assert!(verify_totp(&secret, &code, now).unwrap());
        assert!(!verify_totp(&secret, "000000", now).unwrap());
    }
}
