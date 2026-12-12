//! Admin artifact upload authorize / put / complete (Phase 10).

use auth_core::{hash_session_token, new_session_token};
use crypto_core::{presign_r2_url, sha256_hex, R2PresignConfig};
use serde::{Deserialize, Serialize};
use update_core::{
    assert_authorize, assert_can_accept_bytes, build_object_key, decide_complete, UploadStatus,
    DEFAULT_UPLOAD_TTL_SECS, MAX_UPLOAD_BYTES,
};
use worker::*;

use crate::admin_auth::require_permission;

fn now_ms() -> i64 {
    Date::now().as_millis() as i64
}

fn now_iso() -> String {
    format!("{}", now_ms())
}

fn new_id() -> String {
    let hex = new_session_token().unwrap_or_else(|_| "0".repeat(32));
    format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

fn env_str(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
}

#[derive(Deserialize)]
struct AuthorizeBody {
    product_id: String,
    file_name: String,
    content_type: String,
    #[serde(default)]
    expected_size: Option<u64>,
    #[serde(default)]
    expected_sha256: Option<String>,
}

#[derive(Serialize)]
struct AuthorizeResponse {
    upload_id: String,
    object_key: String,
    expires_at: String,
    max_bytes: u64,
    /// Present when R2 S3 credentials are configured (direct-to-R2).
    #[serde(skip_serializing_if = "Option::is_none")]
    upload_url: Option<String>,
    /// Present for Worker-mediated PUT fallback (small artifacts / no S3 creds).
    #[serde(skip_serializing_if = "Option::is_none")]
    worker_upload_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    upload_token: Option<String>,
    mode: &'static str,
}

#[derive(Deserialize)]
struct UploadRow {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    product_id: String,
    object_key: String,
    #[allow(dead_code)]
    file_name: String,
    content_type: String,
    expected_size: Option<f64>,
    expected_sha256: Option<String>,
    status: String,
    upload_token_hash: String,
    expires_at: String,
}

pub async fn authorize_upload(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "products.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: AuthorizeBody = req.json().await?;
    let safe = match assert_authorize(&body.file_name, &body.content_type, body.expected_size) {
        Ok(s) => s,
        Err(e) => return Response::error(e.to_string(), 400),
    };

    #[derive(Deserialize)]
    struct ProductRow {
        product_code: String,
    }
    let product = db
        .prepare("SELECT product_code FROM products WHERE id = ?1")
        .bind(&[body.product_id.clone().into()])?
        .first::<ProductRow>(None)
        .await?;
    let Some(product) = product else {
        return Response::error("product not found", 404);
    };

    let upload_id = new_id();
    let object_key = build_object_key(&product.product_code, &upload_id, &safe);
    let token = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
    let token_hash = hash_session_token(&token);
    let expires_at = format!("{}", now_ms() + DEFAULT_UPLOAD_TTL_SECS * 1000);
    let now = now_iso();

    if let Some(sz) = body.expected_size {
        db.prepare(
            "INSERT INTO artifact_uploads (
                id, product_id, object_key, file_name, content_type, expected_size, expected_sha256,
                status, upload_token_hash, expires_at, created_by_admin_id, created_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,'pending',?8,?9,?10,?11)",
        )
        .bind(&[
            upload_id.clone().into(),
            body.product_id.clone().into(),
            object_key.clone().into(),
            safe.clone().into(),
            body.content_type.clone().into(),
            (sz as f64).into(),
            body.expected_sha256.clone().unwrap_or_default().into(),
            token_hash.clone().into(),
            expires_at.clone().into(),
            session.admin_user_id.clone().into(),
            now.clone().into(),
        ])?
        .run()
        .await?;
    } else {
        db.prepare(
            "INSERT INTO artifact_uploads (
                id, product_id, object_key, file_name, content_type, expected_size, expected_sha256,
                status, upload_token_hash, expires_at, created_by_admin_id, created_at
             ) VALUES (?1,?2,?3,?4,?5,NULL,?6,'pending',?7,?8,?9,?10)",
        )
        .bind(&[
            upload_id.clone().into(),
            body.product_id.clone().into(),
            object_key.clone().into(),
            safe.into(),
            body.content_type.clone().into(),
            body.expected_sha256.clone().unwrap_or_default().into(),
            token_hash.into(),
            expires_at.clone().into(),
            session.admin_user_id.into(),
            now.into(),
        ])?
        .run()
        .await?;
    }

    let access = env_str(&ctx.env, "R2_ACCESS_KEY_ID");
    let secret = env_str(&ctx.env, "R2_SECRET_ACCESS_KEY");
    let account = env_str(&ctx.env, "R2_ACCOUNT_ID");
    let bucket =
        env_str(&ctx.env, "R2_BUCKET_NAME").unwrap_or_else(|| "softmanager-poc-artifacts".into());

    if let (Some(ak), Some(sk), Some(acct)) = (access, secret, account) {
        let url = presign_r2_url(
            &R2PresignConfig {
                access_key_id: &ak,
                secret_access_key: &sk,
                account_id: &acct,
                bucket: &bucket,
                region: "auto",
            },
            "PUT",
            &object_key,
            Some(&body.content_type),
            now_ms() / 1000,
            DEFAULT_UPLOAD_TTL_SECS as u32,
        )
        .map_err(Error::RustError)?;
        return Response::from_json(&AuthorizeResponse {
            upload_id,
            object_key,
            expires_at,
            max_bytes: MAX_UPLOAD_BYTES,
            upload_url: Some(url),
            worker_upload_path: None,
            upload_token: None,
            mode: "presigned",
        });
    }

    Response::from_json(&AuthorizeResponse {
        upload_id: upload_id.clone(),
        object_key,
        expires_at,
        max_bytes: MAX_UPLOAD_BYTES,
        upload_url: None,
        worker_upload_path: Some(format!("/api/v1/admin/uploads/{upload_id}/content")),
        upload_token: Some(token),
        mode: "worker",
    })
}

async fn load_upload(db: &D1Database, id: &str) -> Result<Option<UploadRow>> {
    db.prepare(
        "SELECT id, product_id, object_key, file_name, content_type, expected_size, expected_sha256,
                status, upload_token_hash, expires_at
         FROM artifact_uploads WHERE id = ?1",
    )
    .bind(&[id.into()])?
    .first::<UploadRow>(None)
    .await
}

pub async fn put_upload_content(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let id = ctx.param("id").cloned().unwrap_or_default();
    let auth = req.headers().get("Authorization")?.unwrap_or_default();
    let token = auth
        .strip_prefix("Bearer ")
        .unwrap_or("")
        .trim()
        .to_string();
    if token.is_empty() {
        return Response::error("unauthorized", 401);
    }
    let Some(row) = load_upload(&db, &id).await? else {
        return Response::error("not found", 404);
    };
    let status = UploadStatus::parse(&row.status).unwrap_or(UploadStatus::Failed);
    let exp = row.expires_at.parse::<i64>().unwrap_or(0);
    if let Err(e) = assert_can_accept_bytes(status, now_ms(), exp) {
        return Response::error(e.to_string(), 401);
    }
    let hash = hash_session_token(&token);
    if hash != row.upload_token_hash {
        return Response::error("unauthorized", 401);
    }

    let bytes = req.bytes().await?;
    if bytes.len() as u64 > MAX_UPLOAD_BYTES {
        return Response::error("too large", 413);
    }
    if let Some(exp_sz) = row.expected_size {
        if (exp_sz as u64) != bytes.len() as u64 {
            return Response::error("size mismatch", 400);
        }
    }
    let digest = sha256_hex(&bytes);
    if let Some(exp) = row.expected_sha256.as_deref() {
        if !exp.is_empty() && !exp.eq_ignore_ascii_case(&digest) {
            return Response::error("checksum mismatch", 400);
        }
    }

    let bucket = ctx.env.bucket("ARTIFACTS")?;
    bucket
        .put(&row.object_key, bytes.clone())
        .http_metadata(HttpMetadata {
            content_type: Some(row.content_type.clone()),
            ..Default::default()
        })
        .execute()
        .await?;

    let now = now_iso();
    db.prepare(
        "UPDATE artifact_uploads SET status = 'uploaded', actual_size = ?1, actual_sha256 = ?2,
            completed_at = ?3 WHERE id = ?4",
    )
    .bind(&[
        (bytes.len() as f64).into(),
        digest.into(),
        now.into(),
        id.into(),
    ])?
    .run()
    .await?;

    #[derive(Serialize)]
    struct Out {
        status: &'static str,
        bytes: usize,
    }
    Response::from_json(&Out {
        status: "uploaded",
        bytes: bytes.len(),
    })
}

pub async fn complete_upload(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.write").await {
        return Ok(res);
    }
    let id = ctx.param("id").cloned().unwrap_or_default();
    let Some(row) = load_upload(&db, &id).await? else {
        return Response::error("not found", 404);
    };
    let status = UploadStatus::parse(&row.status).unwrap_or(UploadStatus::Failed);

    let bucket = ctx.env.bucket("ARTIFACTS")?;
    let object = bucket.get(&row.object_key).execute().await?;
    let exists = object.is_some();
    let (actual_size, actual_sha) = if let Some(obj) = object {
        let size = obj.size();
        let body = obj
            .body()
            .ok_or_else(|| Error::RustError("missing body".into()))?;
        let bytes = body.bytes().await?;
        (Some(size), Some(sha256_hex(&bytes)))
    } else {
        (None, None)
    };

    let expected_size = row.expected_size.map(|s| s as u64).or(actual_size);
    let decision = decide_complete(
        status,
        exists,
        actual_size,
        row.expected_size.map(|s| s as u64).or(expected_size),
        actual_sha.as_deref(),
        row.expected_sha256
            .as_deref()
            .filter(|s| !s.is_empty())
            .or(actual_sha.as_deref()),
    );

    match decision {
        Ok(UploadStatus::Verified) => {
            let now = now_iso();
            db.prepare(
                "UPDATE artifact_uploads SET status = 'verified', actual_size = ?1, actual_sha256 = ?2,
                    completed_at = ?3, error_message = NULL WHERE id = ?4",
            )
            .bind(&[
                (actual_size.unwrap_or(0) as f64).into(),
                actual_sha.clone().unwrap_or_default().into(),
                now.into(),
                id.clone().into(),
            ])?
            .run()
            .await?;
            #[derive(Serialize)]
            struct Out {
                id: String,
                status: &'static str,
                object_key: String,
                sha256: String,
                size: u64,
            }
            Response::from_json(&Out {
                id,
                status: "verified",
                object_key: row.object_key,
                sha256: actual_sha.unwrap_or_default(),
                size: actual_size.unwrap_or(0),
            })
        }
        Ok(_) => Response::error("unexpected", 500),
        Err(e) => {
            let now = now_iso();
            let _ = db
                .prepare(
                    "UPDATE artifact_uploads SET status = 'failed', error_message = ?1, completed_at = ?2
                     WHERE id = ?3",
                )
                .bind(&[e.to_string().into(), now.into(), id.into()])?
                .run()
                .await;
            Response::error(e.to_string(), 400)
        }
    }
}

pub async fn list_uploads(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    // Opportunistic orphan marking
    let now = now_iso();
    let _ = db
        .prepare(
            "UPDATE artifact_uploads SET status = 'orphaned'
             WHERE status IN ('pending','uploaded') AND expires_at < ?1",
        )
        .bind(&[now.into()])?
        .run()
        .await;

    #[derive(Deserialize, Serialize)]
    struct Row {
        id: String,
        product_id: String,
        object_key: String,
        file_name: String,
        status: String,
        actual_sha256: Option<String>,
        actual_size: Option<f64>,
        expires_at: String,
        created_at: String,
    }
    let rows = db
        .prepare(
            "SELECT id, product_id, object_key, file_name, status, actual_sha256, actual_size,
                    expires_at, created_at
             FROM artifact_uploads ORDER BY created_at DESC LIMIT 50",
        )
        .all()
        .await?
        .results::<Row>()?;
    #[derive(Serialize)]
    struct List {
        items: Vec<Row>,
    }
    Response::from_json(&List { items: rows })
}
