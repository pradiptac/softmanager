//! Admin release management (Phase 11).

use api_contracts::{UpdateManifest, UpdateManifestDelta, UpdateManifestFile};
use auth_core::new_session_token;
use serde::{Deserialize, Serialize};
use update_core::{
    apply_action, assert_can_attach_file, assert_can_validate, sign_manifest, ReleaseAction,
    ReleaseStatus,
};
use worker::*;

use crate::admin_auth::require_permission;
use crate::lease_signing::{ensure_public_key_registered, load_signer};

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

#[derive(Deserialize)]
struct CreateReleaseBody {
    product_id: String,
    channel_code: String,
    version: String,
    platform: String,
    architecture: String,
    #[serde(default)]
    release_notes: Option<String>,
    #[serde(default)]
    mandatory: Option<bool>,
    #[serde(default)]
    minimum_supported_version: Option<String>,
    #[serde(default)]
    requires_update_entitlement: Option<bool>,
    #[serde(default)]
    rollout_percentage: Option<i32>,
}

#[derive(Deserialize, Serialize)]
struct ReleaseView {
    id: String,
    product_id: String,
    channel_id: String,
    version: String,
    platform: String,
    architecture: String,
    status: String,
    release_notes: Option<String>,
    mandatory: i64,
    minimum_supported_version: Option<String>,
    requires_update_entitlement: Option<i64>,
    validated_at: Option<String>,
    published_at: Option<String>,
    manifest_sha256: Option<String>,
    created_at: String,
}

pub async fn list_releases(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    let rows = db
        .prepare(
            "SELECT id, product_id, channel_id, version, platform, architecture, status,
                    release_notes, mandatory, minimum_supported_version,
                    requires_update_entitlement, validated_at, published_at, manifest_sha256, created_at
             FROM releases ORDER BY created_at DESC LIMIT 100",
        )
        .all()
        .await?
        .results::<ReleaseView>()?;
    #[derive(Serialize)]
    struct List {
        items: Vec<ReleaseView>,
    }
    Response::from_json(&List { items: rows })
}

pub async fn create_release(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let body: CreateReleaseBody = req.json().await?;
    if body.version.trim().is_empty() {
        return Response::error("version required", 400);
    }

    #[derive(Deserialize)]
    struct ChannelRow {
        id: String,
    }
    let channel = db
        .prepare(
            "SELECT id FROM release_channels
             WHERE product_id = ?1 AND LOWER(channel_code) = LOWER(?2) AND status = 'active'",
        )
        .bind(&[
            body.product_id.clone().into(),
            body.channel_code.trim().into(),
        ])?
        .first::<ChannelRow>(None)
        .await?;
    let Some(channel) = channel else {
        return Response::error("channel not found", 404);
    };

    let id = new_id();
    let now = now_iso();
    let mandatory = if body.mandatory.unwrap_or(false) {
        1.0f64
    } else {
        0.0f64
    };
    let req_ent = if body.requires_update_entitlement.unwrap_or(true) {
        1.0f64
    } else {
        0.0f64
    };

    let inserted = db
        .prepare(
            "INSERT INTO releases (
                id, product_id, channel_id, version, platform, architecture, release_type,
                minimum_supported_version, mandatory, status, release_notes, created_at,
                requires_update_entitlement
             ) VALUES (?1,?2,?3,?4,?5,?6,'full',?7,?8,'draft',?9,?10,?11)",
        )
        .bind(&[
            id.clone().into(),
            body.product_id.clone().into(),
            channel.id.clone().into(),
            body.version.trim().into(),
            body.platform.trim().into(),
            body.architecture.trim().into(),
            body.minimum_supported_version
                .clone()
                .unwrap_or_default()
                .into(),
            mandatory.into(),
            body.release_notes.clone().unwrap_or_default().into(),
            now.clone().into(),
            req_ent.into(),
        ])?
        .run()
        .await;

    if inserted.is_err() {
        return Response::error("release already exists for this tuple", 409);
    }

    if let Some(pct) = body.rollout_percentage {
        let pct = pct.clamp(0, 100) as f64;
        let _ = db
            .prepare(
                "INSERT INTO release_rollouts (id, release_id, rollout_percentage, starts_at, status, created_at)
                 VALUES (?1,?2,?3,?4,'active',?4)",
            )
            .bind(&[new_id().into(), id.clone().into(), pct.into(), now.clone().into()])?
            .run()
            .await;
    }

    let res = Response::from_json(&serde_json::json!({
        "id": id,
        "status": "draft",
        "channel_id": channel.id,
        "created_at": now,
    }))?;
    Ok(res.with_status(201))
}

#[derive(Deserialize)]
struct AttachBody {
    upload_id: String,
    #[serde(default)]
    file_type: Option<String>,
}

pub async fn attach_file(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let release_id = ctx.param("id").cloned().unwrap_or_default();
    let body: AttachBody = req.json().await?;

    #[derive(Deserialize)]
    struct Rel {
        status: String,
    }
    let rel = db
        .prepare("SELECT status FROM releases WHERE id = ?1")
        .bind(&[release_id.clone().into()])?
        .first::<Rel>(None)
        .await?;
    let Some(rel) = rel else {
        return Response::error("not found", 404);
    };
    let status = ReleaseStatus::parse(&rel.status).unwrap_or(ReleaseStatus::Archived);
    if let Err(e) = assert_can_attach_file(status) {
        return Response::error(e.to_string(), 409);
    }

    #[derive(Deserialize)]
    struct Up {
        object_key: String,
        file_name: String,
        actual_sha256: Option<String>,
        actual_size: Option<f64>,
        status: String,
    }
    let up = db
        .prepare(
            "SELECT object_key, file_name, actual_sha256, actual_size, status
             FROM artifact_uploads WHERE id = ?1",
        )
        .bind(&[body.upload_id.into()])?
        .first::<Up>(None)
        .await?;
    let Some(up) = up else {
        return Response::error("upload not found", 404);
    };
    if up.status != "verified" {
        return Response::error("upload not verified", 400);
    }
    let sha = up.actual_sha256.unwrap_or_default();
    let size = up.actual_size.unwrap_or(0.0);
    let file_type = body.file_type.unwrap_or_else(|| "full_installer".into());
    let rf_id = new_id();
    let now = now_iso();
    db.prepare(
        "INSERT INTO release_files (
            id, release_id, file_type, file_name, object_key, file_size, sha256, created_at
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
    )
    .bind(&[
        rf_id.clone().into(),
        release_id.into(),
        file_type.into(),
        up.file_name.into(),
        up.object_key.into(),
        size.into(),
        sha.into(),
        now.into(),
    ])?
    .run()
    .await?;

    #[derive(Serialize)]
    struct Out {
        release_file_id: String,
    }
    Response::from_json(&Out {
        release_file_id: rf_id,
    })
}

pub async fn validate_release(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let release_id = ctx.param("id").cloned().unwrap_or_default();

    #[derive(Deserialize)]
    struct Rel {
        id: String,
        product_id: String,
        channel_id: String,
        version: String,
        platform: String,
        architecture: String,
        status: String,
    }
    let rel = db
        .prepare(
            "SELECT id, product_id, channel_id, version, platform, architecture, status
             FROM releases WHERE id = ?1",
        )
        .bind(&[release_id.clone().into()])?
        .first::<Rel>(None)
        .await?;
    let Some(rel) = rel else {
        return Response::error("not found", 404);
    };
    let status = ReleaseStatus::parse(&rel.status).unwrap_or(ReleaseStatus::Archived);

    #[derive(Deserialize)]
    struct FileRow {
        id: String,
        file_type: String,
        file_name: String,
        sha256: String,
        file_size: f64,
    }
    let files = db
        .prepare(
            "SELECT id, file_type, file_name, sha256, file_size FROM release_files WHERE release_id = ?1",
        )
        .bind(&[release_id.clone().into()])?
        .all()
        .await?
        .results::<FileRow>()?;
    if let Err(e) = assert_can_validate(status, files.len()) {
        return Response::error(e.to_string(), 400);
    }

    #[derive(Deserialize)]
    struct Prod {
        product_code: String,
    }
    let prod = db
        .prepare("SELECT product_code FROM products WHERE id = ?1")
        .bind(&[rel.product_id.into()])?
        .first::<Prod>(None)
        .await?
        .ok_or_else(|| Error::RustError("product missing".into()))?;
    #[derive(Deserialize)]
    struct Ch {
        channel_code: String,
    }
    let ch = db
        .prepare("SELECT channel_code FROM release_channels WHERE id = ?1")
        .bind(&[rel.channel_id.into()])?
        .first::<Ch>(None)
        .await?
        .ok_or_else(|| Error::RustError("channel missing".into()))?;

    #[derive(Deserialize)]
    struct DeltaRow {
        from_version: String,
        patch_format: String,
        base_artifact_hash: String,
        result_artifact_hash: String,
        patch_file_id: String,
    }
    let deltas = db
        .prepare(
            "SELECT from_version, patch_format, base_artifact_hash, result_artifact_hash, patch_file_id
             FROM release_deltas WHERE to_release_id = ?1 AND status = 'active' LIMIT 1",
        )
        .bind(&[release_id.clone().into()])?
        .all()
        .await?
        .results::<DeltaRow>()?;
    let delta = deltas.into_iter().next().map(|d| UpdateManifestDelta {
        from_version: d.from_version,
        patch_format: d.patch_format,
        base_artifact_hash: d.base_artifact_hash,
        result_artifact_hash: d.result_artifact_hash,
        release_file_id: d.patch_file_id,
    });

    let now = now_iso();
    let manifest = UpdateManifest {
        product_code: prod.product_code,
        version: rel.version,
        channel: ch.channel_code,
        platform: rel.platform,
        architecture: rel.architecture,
        release_id: rel.id.clone(),
        created_at: now.clone(),
        files: files
            .into_iter()
            .map(|f| UpdateManifestFile {
                file_type: f.file_type,
                file_name: f.file_name,
                release_file_id: f.id,
                sha256: f.sha256,
                size: f.file_size as u64,
            })
            .collect(),
        delta,
        signing_key_id: String::new(),
    };

    let signer = load_signer(&ctx.env)?;
    let _ = ensure_public_key_registered(&db, &signer).await;
    let signed = sign_manifest(&signer.keypair, &signer.key_id, manifest)
        .map_err(|e| Error::RustError(e.to_string()))?;
    let manifest_json =
        serde_json::to_string(&signed).map_err(|e| Error::RustError(e.to_string()))?;
    let sha = crypto_core::sha256_hex(manifest_json.as_bytes());
    let object_key = format!("manifests/{}/{}.json", rel.id, sha);

    let bucket = ctx.env.bucket("ARTIFACTS")?;
    bucket
        .put(&object_key, manifest_json.into_bytes())
        .http_metadata(HttpMetadata {
            content_type: Some("application/json".into()),
            ..Default::default()
        })
        .execute()
        .await?;

    db.prepare(
        "UPDATE releases SET manifest_object_key = ?1, manifest_sha256 = ?2,
            manifest_signature = ?3, signing_key_id = ?4, validated_at = ?5
         WHERE id = ?6",
    )
    .bind(&[
        object_key.clone().into(),
        sha.clone().into(),
        signed.signature.clone().into(),
        signer.key_id.into(),
        now.clone().into(),
        release_id.into(),
    ])?
    .run()
    .await?;

    #[derive(Serialize)]
    struct Out {
        status: &'static str,
        validated_at: String,
        manifest_object_key: String,
        manifest_sha256: String,
        signature: String,
    }
    Response::from_json(&Out {
        status: "validated",
        validated_at: now,
        manifest_object_key: object_key,
        manifest_sha256: sha,
        signature: signed.signature,
    })
}

async fn transition(
    req: Request,
    ctx: RouteContext<()>,
    action: ReleaseAction,
) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let release_id = ctx.param("id").cloned().unwrap_or_default();
    #[derive(Deserialize)]
    struct Rel {
        status: String,
        validated_at: Option<String>,
        manifest_signature: Option<String>,
    }
    let rel = db
        .prepare("SELECT status, validated_at, manifest_signature FROM releases WHERE id = ?1")
        .bind(&[release_id.clone().into()])?
        .first::<Rel>(None)
        .await?;
    let Some(rel) = rel else {
        return Response::error("not found", 404);
    };
    let status = ReleaseStatus::parse(&rel.status).unwrap_or(ReleaseStatus::Archived);
    let validated = rel.validated_at.is_some()
        && rel
            .manifest_signature
            .as_deref()
            .filter(|s| !s.is_empty())
            .is_some();
    let next = match apply_action(status, action, validated) {
        Ok(s) => s,
        Err(e) => return Response::error(e.to_string(), 409),
    };
    let now = now_iso();
    match next {
        ReleaseStatus::Published => {
            db.prepare("UPDATE releases SET status = 'published', published_at = ?1 WHERE id = ?2")
                .bind(&[now.into(), release_id.clone().into()])?
                .run()
                .await?;
        }
        other => {
            db.prepare("UPDATE releases SET status = ?1 WHERE id = ?2")
                .bind(&[other.as_str().into(), release_id.clone().into()])?
                .run()
                .await?;
        }
    }
    #[derive(Serialize)]
    struct Out {
        id: String,
        status: String,
    }
    Response::from_json(&Out {
        id: release_id,
        status: next.as_str().into(),
    })
}

pub async fn publish_release(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition(req, ctx, ReleaseAction::Publish).await
}

pub async fn disable_release(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition(req, ctx, ReleaseAction::Disable).await
}

pub async fn rollback_release(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition(req, ctx, ReleaseAction::Rollback).await
}

#[derive(Deserialize)]
struct RegisterDeltaBody {
    from_version: String,
    patch_file_id: String,
    base_artifact_hash: String,
    result_artifact_hash: String,
    #[serde(default)]
    patch_format: Option<String>,
}

/// Register a direct base→target differential for a release (Phase 13).
pub async fn register_delta(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let release_id = ctx.param("id").cloned().unwrap_or_default();
    let body: RegisterDeltaBody = req.json().await?;
    if body.from_version.trim().is_empty()
        || body.base_artifact_hash.trim().is_empty()
        || body.result_artifact_hash.trim().is_empty()
    {
        return Response::error("from_version and hashes required", 400);
    }
    let format = body
        .patch_format
        .unwrap_or_else(|| update_core::PATCH_FORMAT.into());
    if format != update_core::PATCH_FORMAT {
        return Response::error("unsupported patch format", 400);
    }

    #[derive(Deserialize)]
    struct Rel {
        product_id: String,
        platform: String,
        architecture: String,
        status: String,
    }
    let rel = db
        .prepare("SELECT product_id, platform, architecture, status FROM releases WHERE id = ?1")
        .bind(&[release_id.clone().into()])?
        .first::<Rel>(None)
        .await?;
    let Some(rel) = rel else {
        return Response::error("not found", 404);
    };
    let status = ReleaseStatus::parse(&rel.status).unwrap_or(ReleaseStatus::Archived);
    // Deltas only while draft so published artifacts stay immutable.
    if !matches!(status, ReleaseStatus::Draft) {
        return Response::error("deltas only while release is draft", 409);
    }

    #[derive(Deserialize)]
    struct FileRow {
        id: String,
        file_type: String,
    }
    let file = db
        .prepare("SELECT id, file_type FROM release_files WHERE id = ?1 AND release_id = ?2")
        .bind(&[body.patch_file_id.clone().into(), release_id.clone().into()])?
        .first::<FileRow>(None)
        .await?;
    let Some(file) = file else {
        return Response::error("patch file not found on release", 404);
    };
    if file.file_type != "differential_patch" {
        return Response::error("patch_file_id must be differential_patch", 400);
    }

    let id = new_id();
    let now = now_iso();
    let inserted = db
        .prepare(
            "INSERT INTO release_deltas (
                id, product_id, platform, architecture, from_version, to_release_id,
                patch_file_id, patch_format, base_artifact_hash, result_artifact_hash,
                status, created_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,'active',?11)",
        )
        .bind(&[
            id.clone().into(),
            rel.product_id.into(),
            rel.platform.into(),
            rel.architecture.into(),
            body.from_version.trim().into(),
            release_id.into(),
            file.id.into(),
            format.into(),
            body.base_artifact_hash.trim().to_ascii_lowercase().into(),
            body.result_artifact_hash.trim().to_ascii_lowercase().into(),
            now.into(),
        ])?
        .run()
        .await;

    if inserted.is_err() {
        return Response::error("delta already exists for this base/target", 409);
    }

    #[derive(Serialize)]
    struct Out {
        delta_id: String,
        patch_format: &'static str,
    }
    Ok(Response::from_json(&Out {
        delta_id: id,
        patch_format: update_core::PATCH_FORMAT,
    })?
    .with_status(201))
}

pub async fn list_channels(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    #[derive(Deserialize, Serialize)]
    struct Row {
        id: String,
        product_id: String,
        channel_code: String,
        name: String,
        status: String,
    }
    let rows = db
        .prepare(
            "SELECT id, product_id, channel_code, name, status FROM release_channels
             ORDER BY product_id, channel_code",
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

#[derive(Deserialize)]
struct RolloutBody {
    #[serde(default)]
    percentage: Option<i32>,
    #[serde(default)]
    paused: Option<bool>,
    #[serde(default)]
    status: Option<String>,
}

pub async fn set_rollout(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "releases.write").await {
        return Ok(res);
    }
    let release_id = ctx.param("id").cloned().unwrap_or_default();
    let body: RolloutBody = req.json().await?;
    let now = now_iso();
    let status = if body.paused == Some(true) {
        "paused".to_string()
    } else {
        body.status
            .clone()
            .unwrap_or_else(|| "active".into())
            .to_lowercase()
    };
    if !matches!(
        status.as_str(),
        "active" | "paused" | "completed" | "cancelled"
    ) {
        return Response::error("invalid rollout status", 400);
    }
    let pct = body.percentage.unwrap_or(100).clamp(0, 100) as f64;
    db.prepare(
        "UPDATE release_rollouts SET status = 'cancelled' WHERE release_id = ?1 AND status IN ('active','paused')",
    )
    .bind(&[release_id.clone().into()])?
    .run()
    .await?;
    db.prepare(
        "INSERT INTO release_rollouts (id, release_id, rollout_percentage, starts_at, status, created_at)
         VALUES (?1,?2,?3,?4,?5,?4)",
    )
    .bind(&[
        new_id().into(),
        release_id.clone().into(),
        pct.into(),
        now.into(),
        status.clone().into(),
    ])?
    .run()
    .await?;
    Response::from_json(&serde_json::json!({
        "release_id": release_id,
        "rollout_percentage": pct,
        "status": status,
    }))
}
