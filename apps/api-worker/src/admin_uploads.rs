//! Admin artifact upload authorize / put / complete (Phase 10).

use auth_core::{hash_session_token, new_session_token};
use crypto_core::{presign_r2_url, sha256_hex, R2PresignConfig, Sha256Hasher};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use update_core::{
    assert_authorize_with_limit, assert_can_accept_bytes, build_object_key, decide_complete,
    UploadStatus, DEFAULT_UPLOAD_TTL_SECS, MAX_PRESIGNED_UPLOAD_BYTES, MAX_UPLOAD_BYTES,
};
use worker::*;

use crate::admin_auth::require_permission;

fn now_ms() -> i64 {
    crate::timefmt::now_ms()
}

fn now_iso() -> String {
    crate::timefmt::now_iso()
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
    let session = match require_permission(&db, &req, &ctx.env, "releases.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: AuthorizeBody = req.json().await?;

    let access = env_str(&ctx.env, "R2_ACCESS_KEY_ID");
    let secret = env_str(&ctx.env, "R2_SECRET_ACCESS_KEY");
    let account = env_str(&ctx.env, "R2_ACCOUNT_ID");
    let presign_ready = access.is_some() && secret.is_some() && account.is_some();
    let size_cap = if presign_ready {
        MAX_PRESIGNED_UPLOAD_BYTES
    } else {
        MAX_UPLOAD_BYTES
    };
    let safe = match assert_authorize_with_limit(
        &body.file_name,
        &body.content_type,
        body.expected_size,
        size_cap,
    ) {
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
    // Store expires_at as ISO so list/orphan comparisons match created_at style.
    let expires_ms = now_ms() + DEFAULT_UPLOAD_TTL_SECS * 1000;
    let expires_at = crate::timefmt::ms_to_iso(expires_ms);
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
            max_bytes: MAX_PRESIGNED_UPLOAD_BYTES,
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
    let exp = crate::timefmt::parse_ms(&row.expires_at).unwrap_or(0);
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
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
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
        // Stream-hash so large installers do not OOM / hang the Worker on complete.
        let body = obj
            .body()
            .ok_or_else(|| Error::RustError("missing body".into()))?;
        let mut stream = body.stream()?;
        let mut hasher = Sha256Hasher::new();
        let mut hashed: u64 = 0;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            hashed = hashed.saturating_add(chunk.len() as u64);
            hasher.update(&chunk);
        }
        if hashed != size {
            return Response::error(
                format!("size mismatch while hashing: got {hashed}, expected {size}"),
                400,
            );
        }
        (Some(size), Some(hasher.finalize_hex()))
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
    // Opportunistic orphan marking. expires_at may be ISO (new) or epoch-millis (legacy).
    mark_orphans(&db).await?;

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
             FROM artifact_uploads ORDER BY created_at DESC LIMIT 200",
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

async fn mark_orphans(db: &D1Database) -> Result<()> {
    let now = now_ms();
    // ISO cutoff catches ISO-stored expiry; millis cutoff catches legacy rows.
    let iso_cutoff = crate::timefmt::ms_to_iso(now);
    let ms_cutoff = format!("{now}");
    let _ = db
        .prepare(
            "UPDATE artifact_uploads SET status = 'orphaned'
             WHERE status IN ('pending','uploaded')
               AND (
                 (expires_at LIKE '%T%' AND expires_at < ?1)
                 OR (expires_at NOT LIKE '%T%' AND expires_at < ?2)
               )",
        )
        .bind(&[iso_cutoff.into(), ms_cutoff.into()])?
        .run()
        .await;
    Ok(())
}

#[derive(Deserialize)]
struct PurgeBody {
    #[serde(default)]
    ids: Vec<String>,
    /// When true, purge every orphaned/failed/expired row (ignores ids).
    #[serde(default)]
    all_stale: bool,
}

/// Delete orphaned / failed / expired upload rows and their R2 objects.
pub async fn purge_uploads(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let body: PurgeBody = req.json().await.unwrap_or(PurgeBody {
        ids: Vec::new(),
        all_stale: false,
    });
    mark_orphans(&db).await?;

    #[derive(Deserialize)]
    struct KeyRow {
        id: String,
        object_key: String,
        status: String,
    }

    let rows: Vec<KeyRow> = if body.all_stale {
        db.prepare(
            "SELECT id, object_key, status FROM artifact_uploads
             WHERE status IN ('orphaned','failed','expired')
             ORDER BY created_at DESC LIMIT 500",
        )
        .all()
        .await?
        .results::<KeyRow>()?
    } else if body.ids.is_empty() {
        Vec::new()
    } else {
        let mut out = Vec::new();
        for id in &body.ids {
            if let Some(row) = db
                .prepare("SELECT id, object_key, status FROM artifact_uploads WHERE id = ?1")
                .bind(&[id.clone().into()])?
                .first::<KeyRow>(None)
                .await?
            {
                if matches!(
                    row.status.as_str(),
                    "orphaned" | "failed" | "expired" | "pending" | "uploaded"
                ) {
                    out.push(row);
                }
            }
        }
        out
    };

    let bucket = ctx.env.bucket("ARTIFACTS")?;
    let mut deleted = 0u32;
    let mut r2_errors = 0u32;
    for row in &rows {
        if bucket.delete(&row.object_key).await.is_err() {
            r2_errors += 1;
        }
        db.prepare("DELETE FROM artifact_uploads WHERE id = ?1")
            .bind(&[row.id.clone().into()])?
            .run()
            .await?;
        deleted += 1;
    }

    #[derive(Serialize)]
    struct Out {
        deleted: u32,
        r2_delete_errors: u32,
    }
    Response::from_json(&Out {
        deleted,
        r2_delete_errors: r2_errors,
    })
}
