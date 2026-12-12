//! AWS SigV4 query-string signing for R2 S3-compatible PUT/GET.
//!
//! Uses HMAC-SHA256 only (Wasm-safe). Credentials must come from Worker secrets —
//! never from the admin SPA or client SDKs.

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct R2PresignConfig<'a> {
    pub access_key_id: &'a str,
    pub secret_access_key: &'a str,
    pub account_id: &'a str,
    pub bucket: &'a str,
    pub region: &'a str, // typically "auto" for R2
}

/// Build a presigned HTTPS URL for `PUT`/`GET` of `object_key` that expires in `expires_secs`.
pub fn presign_r2_url(
    cfg: &R2PresignConfig<'_>,
    method: &str,
    object_key: &str,
    content_type: Option<&str>,
    now_unix: i64,
    expires_secs: u32,
) -> Result<String, String> {
    let host = format!("{}.r2.cloudflarestorage.com", cfg.account_id);
    let amz_date = format_amz_date(now_unix);
    let date_stamp = &amz_date[..8];
    let credential_scope = format!("{}/{}/s3/aws4_request", date_stamp, cfg.region);
    let credential = format!("{}/{}", cfg.access_key_id, credential_scope);

    let mut query: Vec<(String, String)> = vec![
        ("X-Amz-Algorithm".into(), "AWS4-HMAC-SHA256".into()),
        ("X-Amz-Credential".into(), credential),
        ("X-Amz-Date".into(), amz_date.clone()),
        ("X-Amz-Expires".into(), expires_secs.to_string()),
        ("X-Amz-SignedHeaders".into(), "host".into()),
    ];
    // Content-Type is not a signed header for query auth here; clients should send the
    // content type they declared. R2 accepts PUT without requiring it in the signature.
    let _ = content_type;

    query.sort_by(|a, b| a.0.cmp(&b.0));
    let canonical_querystring = query
        .iter()
        .map(|(k, v)| format!("{}={}", uri_encode(k), uri_encode(v)))
        .collect::<Vec<_>>()
        .join("&");

    let canonical_uri = format!("/{}/{}", cfg.bucket, object_key_segments(object_key));
    let canonical_headers = format!("host:{host}\n");
    let signed_headers = "host";
    let payload_hash = "UNSIGNED-PAYLOAD";

    let canonical_request = format!(
        "{method}\n{canonical_uri}\n{canonical_querystring}\n{canonical_headers}\n{signed_headers}\n{payload_hash}"
    );
    let canonical_request_hash = hex::encode(Sha256::digest(canonical_request.as_bytes()));
    let string_to_sign =
        format!("AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{canonical_request_hash}");

    let signing_key = derive_signing_key(cfg.secret_access_key, date_stamp, cfg.region, "s3")?;
    let signature = hex::encode(hmac_sha256(&signing_key, string_to_sign.as_bytes())?);

    Ok(format!(
        "https://{host}{canonical_uri}?{canonical_querystring}&X-Amz-Signature={signature}"
    ))
}

fn object_key_segments(key: &str) -> String {
    key.split('/').map(uri_encode).collect::<Vec<_>>().join("/")
}

fn format_amz_date(now_unix: i64) -> String {
    // YYYYMMDD'T'HHMMSS'Z' — approximate from unix seconds without chrono crate.
    let days = now_unix.div_euclid(86400);
    let tod = now_unix.rem_euclid(86400) as u32;
    let (y, m, d) = civil_from_days(days);
    let hh = tod / 3600;
    let mm = (tod % 3600) / 60;
    let ss = tod % 60;
    format!("{y:04}{m:02}{d:02}T{hh:02}{mm:02}{ss:02}Z")
}

/// Howard Hinnant civil_from_days (proleptic Gregorian).
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d as u32)
}

fn derive_signing_key(
    secret: &str,
    date_stamp: &str,
    region: &str,
    service: &str,
) -> Result<Vec<u8>, String> {
    let k_date = hmac_sha256(format!("AWS4{secret}").as_bytes(), date_stamp.as_bytes())?;
    let k_region = hmac_sha256(&k_date, region.as_bytes())?;
    let k_service = hmac_sha256(&k_region, service.as_bytes())?;
    hmac_sha256(&k_service, b"aws4_request")
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Result<Vec<u8>, String> {
    let mut mac = HmacSha256::new_from_slice(key).map_err(|e| e.to_string())?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().to_vec())
}

fn uri_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amz_date_epoch() {
        // 2026-01-01 00:00:00 UTC ≈ 1767225600 (approx; verify format length)
        let s = format_amz_date(1_767_225_600);
        assert_eq!(s.len(), 16);
        assert!(s.ends_with('Z'));
        assert_eq!(&s[8..9], "T");
    }

    #[test]
    fn presign_is_stable_shape() {
        let cfg = R2PresignConfig {
            access_key_id: "AKIAEXAMPLE",
            secret_access_key: "secret",
            account_id: "acct",
            bucket: "bucket",
            region: "auto",
        };
        let url = presign_r2_url(
            &cfg,
            "PUT",
            "a/b.bin",
            Some("application/octet-stream"),
            1_700_000_000,
            600,
        )
        .unwrap();
        assert!(url.starts_with("https://acct.r2.cloudflarestorage.com/bucket/a/b.bin?"));
        assert!(url.contains("X-Amz-Algorithm=AWS4-HMAC-SHA256"));
        assert!(url.contains("X-Amz-Signature="));
    }
}
