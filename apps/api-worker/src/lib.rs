//! Phase 0 API Worker proof of concept.
//!
//! Demonstrates HTTP routing, D1, R2, CSPRNG, and Ed25519 without licensing logic.

use crypto_core::{sha256_hex, verify, KeyPair};
use serde::Serialize;
use worker::*;

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
    phase: &'static str,
}

#[derive(Serialize)]
struct D1Response {
    key: String,
    value: String,
    updated_at: String,
}

#[derive(Serialize)]
struct R2Response {
    key: String,
    bytes: usize,
    sha256: String,
    body: String,
}

#[derive(Serialize)]
struct CryptoResponse {
    public_key_hex: String,
    message: String,
    signature_hex: String,
    verified: bool,
    random_hex: String,
    sha256_of_message: String,
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    Router::new()
        .get_async("/health", |_req, _ctx| async move {
            Response::from_json(&HealthResponse {
                status: "ok",
                service: "softmanager-api-poc",
                phase: "0",
            })
        })
        .get_async("/poc/d1", |_req, ctx| async move {
            let db = ctx.env.d1("DB")?;
            let now = format!("{}", Date::now().as_millis());
            let key = "phase0";
            let value = format!("hello-from-d1@{now}");

            db.prepare(
                "INSERT INTO poc_kv (key, value, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            )
            .bind(&[key.into(), value.clone().into(), now.clone().into()])?
            .run()
            .await?;

            let row = db
                .prepare("SELECT key, value, updated_at FROM poc_kv WHERE key = ?1")
                .bind(&[key.into()])?
                .first::<D1Row>(None)
                .await?
                .ok_or_else(|| Error::RustError("poc_kv row missing after insert".into()))?;

            Response::from_json(&D1Response {
                key: row.key,
                value: row.value,
                updated_at: row.updated_at,
            })
        })
        .get_async("/poc/r2", |_req, ctx| async move {
            let bucket = ctx.env.bucket("ARTIFACTS")?;
            let object_key = "poc/phase0.txt";
            let payload = b"softmanager-phase0-r2-object";

            bucket
                .put(object_key, payload.to_vec())
                .http_metadata(HttpMetadata {
                    content_type: Some("text/plain".into()),
                    ..Default::default()
                })
                .execute()
                .await?;

            let object = bucket
                .get(object_key)
                .execute()
                .await?
                .ok_or_else(|| Error::RustError("R2 object missing after put".into()))?;

            let body = object.body().ok_or_else(|| {
                Error::RustError("R2 object returned without body".into())
            })?;
            let bytes = body.bytes().await?;
            let text = String::from_utf8_lossy(&bytes).into_owned();

            Response::from_json(&R2Response {
                key: object_key.into(),
                bytes: bytes.len(),
                sha256: sha256_hex(&bytes),
                body: text,
            })
        })
        .get_async("/poc/crypto", |_req, _ctx| async move {
            let kp = KeyPair::generate();
            let message = b"phase-0-ed25519-poc";
            let signature = kp.sign(message);
            let verified = verify(&kp.public_key_bytes(), message, &signature);

            let mut random = [0u8; 16];
            crypto_core::fill_random(&mut random)
                .map_err(|e| Error::RustError(format!("getrandom failed: {e}")))?;

            Response::from_json(&CryptoResponse {
                public_key_hex: kp.public_key_hex(),
                message: String::from_utf8_lossy(message).into_owned(),
                signature_hex: hex::encode(signature),
                verified,
                random_hex: hex::encode(random),
                sha256_of_message: sha256_hex(message),
            })
        })
        .get_async("/", |_req, _ctx| async move {
            Response::ok(
                "softmanager Phase 0 PoC — try /health, /poc/d1, /poc/r2, /poc/crypto",
            )
        })
        .run(req, env)
        .await
}

#[derive(serde::Deserialize)]
struct D1Row {
    key: String,
    value: String,
    updated_at: String,
}
