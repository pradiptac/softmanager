//! Client update check + secure download authorization (Phase 12).

use api_contracts::{
    DownloadAuthorizeRequest, DownloadAuthorizeResponse, UpdateCheckRequest, UpdateCheckResponse,
    UpdateManifestRef, UpdateResultRequest, UpdateResultResponse,
};
use auth_core::new_session_token;
use crypto_core::{presign_r2_url, sha256_hex, R2PresignConfig};
use entitlement_core::{evaluate, EntitlementSnapshot};
use licensing_core::{
    license_allows_activation_with_grace, LicenseStatus, LicenseType, UpdateEntitlementStatus,
};
use serde::Deserialize;
use update_core::{
    assert_download_allowed, can_use_delta, select_release, CandidateRelease, DeliveryError,
    EligibilityInput, ReleaseStatus, DEFAULT_DOWNLOAD_TTL_SECS, MAX_DOWNLOAD_PROXY_BYTES,
};
use worker::*;

use crate::timefmt::{now_iso, now_ms, parse_ms};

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

fn env_flag(env: &Env, name: &str) -> bool {
    env_str(env, name).map(|v| v == "1").unwrap_or(false)
}

fn delivery_status(err: DeliveryError) -> u16 {
    match err {
        DeliveryError::UnauthorizedActivation | DeliveryError::LicenseInvalid => 401,
        DeliveryError::UpdatesNotEntitled | DeliveryError::ChannelDenied => 403,
        DeliveryError::NoEligibleRelease | DeliveryError::ReleaseUnavailable => 404,
        DeliveryError::FileNotFound | DeliveryError::TokenInvalid => 404,
        DeliveryError::ArbitraryKeyRejected => 400,
    }
}

#[derive(Deserialize)]
struct ActivationCtx {
    activation_id: String,
    license_id: String,
    product_id: String,
    product_code: String,
    activation_status: String,
    license_status: String,
    license_type: String,
    starts_at: String,
    expires_at: Option<String>,
    #[serde(default)]
    grace_days: Option<f64>,
}

async fn load_activation(db: &D1Database, activation_id: &str) -> Result<Option<ActivationCtx>> {
    db.prepare(
        "SELECT a.id as activation_id, a.license_id, a.product_id, a.status as activation_status,
                l.status as license_status, l.license_type, l.starts_at, l.expires_at, l.grace_days,
                p.product_code
         FROM license_activations a
         JOIN licenses l ON l.id = a.license_id
         JOIN products p ON p.id = a.product_id
         WHERE a.id = ?1",
    )
    .bind(&[activation_id.into()])?
    .first::<ActivationCtx>(None)
    .await
}

#[derive(Deserialize)]
struct EntRow {
    status: String,
    starts_at: Option<String>,
    ends_at: Option<String>,
    allowed_channels_json: String,
}

async fn load_update_entitlement(db: &D1Database, license_id: &str) -> Result<Option<EntRow>> {
    db.prepare(
        "SELECT status, starts_at, ends_at, allowed_channels_json FROM update_entitlements
         WHERE license_id = ?1 ORDER BY created_at DESC LIMIT 1",
    )
    .bind(&[license_id.into()])?
    .first::<EntRow>(None)
    .await
}

fn parse_channels(raw: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(raw).unwrap_or_default()
}

struct Authz {
    input: EligibilityOwned,
}

struct EligibilityOwned {
    activation_active: bool,
    license_allows_usage: bool,
    updates_allowed: bool,
    allowed_channels: Vec<String>,
    product_id: String,
    activation_id: String,
}

fn eligibility_ref<'a>(o: &'a EligibilityOwned) -> EligibilityInput<'a> {
    EligibilityInput {
        activation_active: o.activation_active,
        license_allows_usage: o.license_allows_usage,
        updates_allowed: o.updates_allowed,
        allowed_channels: &o.allowed_channels,
        product_matches: true, // set by caller when comparing products
        requested_platform: "",
        requested_architecture: "",
        requested_channel: "",
        current_version: "",
        activation_id: &o.activation_id,
    }
}

async fn authorize_context(
    db: &D1Database,
    activation_id: &str,
    product_code: Option<&str>,
) -> Result<std::result::Result<Authz, DeliveryError>> {
    let Some(act) = load_activation(db, activation_id).await? else {
        return Ok(Err(DeliveryError::UnauthorizedActivation));
    };
    let activation_active = act.activation_status == "active";
    let Some(status) = LicenseStatus::parse(&act.license_status) else {
        return Ok(Err(DeliveryError::LicenseInvalid));
    };
    let Some(ltype) = LicenseType::parse(&act.license_type) else {
        return Ok(Err(DeliveryError::LicenseInvalid));
    };
    let grace_ms = (act.grace_days.unwrap_or(0.0) as i64).saturating_mul(24 * 60 * 60 * 1000);
    let license_allows_usage = license_allows_activation_with_grace(
        status,
        ltype,
        now_ms(),
        parse_ms(&act.starts_at),
        act.expires_at.as_deref().and_then(parse_ms),
        grace_ms,
    )
    .is_ok();

    let ent = load_update_entitlement(db, &act.license_id).await?;
    let (update_status, updates_ended, channels) = match &ent {
        Some(e) => {
            let st = UpdateEntitlementStatus::parse(&e.status);
            let not_started = e
                .starts_at
                .as_deref()
                .and_then(parse_ms)
                .map(|t| t > now_ms())
                .unwrap_or(false);
            let ended = not_started
                || e.ends_at
                    .as_deref()
                    .and_then(parse_ms)
                    .map(|t| t < now_ms())
                    .unwrap_or(false);
            (st, ended, parse_channels(&e.allowed_channels_json))
        }
        None => (None, true, Vec::new()),
    };

    let snap = EntitlementSnapshot {
        license_id: domain::EntityId(act.license_id.clone()),
        license_type: ltype,
        license_status: status,
        update_status,
        updates_ended: updates_ended
            || !matches!(update_status, Some(UpdateEntitlementStatus::Active)),
    };
    let eval = evaluate(&snap);

    if let Some(pc) = product_code {
        if !act.product_code.eq_ignore_ascii_case(pc) {
            return Ok(Err(DeliveryError::NoEligibleRelease));
        }
    }

    Ok(Ok(Authz {
        input: EligibilityOwned {
            activation_active,
            license_allows_usage: license_allows_usage && eval.usage_allowed,
            updates_allowed: eval.updates_allowed,
            allowed_channels: if channels.is_empty() {
                vec!["stable".into()]
            } else {
                channels
            },
            product_id: act.product_id,
            activation_id: act.activation_id,
        },
    }))
}

#[derive(Deserialize)]
struct RelRow {
    id: String,
    version: String,
    status: String,
    platform: String,
    architecture: String,
    channel_code: String,
    #[serde(default)]
    channel_status: Option<String>,
    requires_update_entitlement: Option<f64>,
    rollout_percentage: Option<f64>,
    #[serde(default)]
    mandatory: Option<f64>,
    #[serde(default)]
    minimum_supported_version: Option<String>,
    manifest_object_key: Option<String>,
    manifest_sha256: Option<String>,
    manifest_signature: Option<String>,
    signing_key_id: Option<String>,
}

async fn load_candidates(
    db: &D1Database,
    product_id: &str,
) -> Result<Vec<(CandidateRelease, RelRow)>> {
    let rows = db
        .prepare(
            "SELECT r.id, r.version, r.status, r.platform, r.architecture,
                    c.channel_code, c.status as channel_status, r.requires_update_entitlement,
                    r.mandatory, r.minimum_supported_version,
                    (SELECT CASE
                        WHEN rr.status = 'paused' THEN 0
                        WHEN rr.status != 'active' THEN 0
                        ELSE rr.rollout_percentage
                     END FROM release_rollouts rr
                     WHERE rr.release_id = r.id
                     ORDER BY rr.created_at DESC LIMIT 1) as rollout_percentage,
                    r.manifest_object_key, r.manifest_sha256, r.manifest_signature, r.signing_key_id
             FROM releases r
             JOIN release_channels c ON c.id = r.channel_id
             WHERE r.product_id = ?1 AND r.status = 'published'
               AND NOT EXISTS (
                 SELECT 1 FROM product_platforms pp
                 WHERE pp.product_id = r.product_id
                   AND LOWER(pp.os) = LOWER(r.platform)
                   AND LOWER(pp.architecture) = LOWER(r.architecture)
                   AND pp.is_supported = 0
               )",
        )
        .bind(&[product_id.into()])?
        .all()
        .await?
        .results::<RelRow>()?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let status = ReleaseStatus::parse(&r.status).unwrap_or(ReleaseStatus::Archived);
            let cand = CandidateRelease {
                release_id: r.id.clone(),
                version: r.version.clone(),
                status,
                platform: r.platform.clone(),
                architecture: r.architecture.clone(),
                channel_code: r.channel_code.clone(),
                requires_update_entitlement: r
                    .requires_update_entitlement
                    .map(|v| v as i64 != 0)
                    .unwrap_or(true),
                rollout_percentage: r.rollout_percentage.map(|v| v as i32).unwrap_or(100),
                mandatory: r.mandatory.map(|v| v as i64 != 0).unwrap_or(false),
                minimum_supported_version: r.minimum_supported_version.clone(),
                channel_active: r
                    .channel_status
                    .as_deref()
                    .map(|s| s.eq_ignore_ascii_case("active"))
                    .unwrap_or(true),
            };
            (cand, r)
        })
        .collect())
}

pub async fn check_updates(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: UpdateCheckRequest = req.json().await?;
    let activation_id = body.activation_id.trim();
    if activation_id.is_empty() {
        return Response::error("activation_id required", 400);
    }

    let authz =
        match authorize_context(&db, activation_id, Some(body.product_code.0.trim())).await? {
            Ok(a) => a,
            Err(e) => return Response::error(e.to_string(), delivery_status(e)),
        };

    let pairs = load_candidates(&db, &authz.input.product_id).await?;
    let candidates: Vec<CandidateRelease> = pairs.iter().map(|(c, _)| c.clone()).collect();

    let mut input = eligibility_ref(&authz.input);
    input.product_matches = true;
    input.requested_platform = body.platform.trim();
    input.requested_architecture = body.architecture.trim();
    input.requested_channel = body.channel.trim();
    input.current_version = body.current_version.trim();

    let selected = match select_release(&input, &candidates) {
        Ok(s) => s,
        Err(DeliveryError::NoEligibleRelease) => {
            return Response::from_json(&UpdateCheckResponse {
                update_available: false,
                target_version: None,
                update_type: None,
                release_id: None,
                manifest: None,
                patch_from_version: None,
                mandatory: None,
                minimum_supported_version: None,
                server_time: now_iso(),
            });
        }
        Err(e) => return Response::error(e.to_string(), delivery_status(e)),
    };

    let row = pairs
        .iter()
        .find(|(c, _)| c.release_id == selected.release_id)
        .map(|(_, r)| r);

    let manifest = row.and_then(|r| {
        Some(UpdateManifestRef {
            object_key: r.manifest_object_key.clone()?,
            sha256: r.manifest_sha256.clone()?,
            signature: r.manifest_signature.clone()?,
            signing_key_id: r.signing_key_id.clone().unwrap_or_default(),
        })
    });

    // Prefer a direct differential when the client reports an exact base hash.
    let mut update_type = "full".to_string();
    let mut patch_from_version = None;
    if let Some(hash) = body
        .installed_artifact_hash
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        #[derive(Deserialize)]
        struct DeltaHit {
            from_version: String,
            patch_format: String,
            base_artifact_hash: String,
        }
        if let Some(hit) = db
            .prepare(
                "SELECT from_version, patch_format, base_artifact_hash FROM release_deltas
                 WHERE to_release_id = ?1 AND status = 'active'
                   AND LOWER(base_artifact_hash) = LOWER(?2)
                 LIMIT 1",
            )
            .bind(&[selected.release_id.clone().into(), hash.into()])?
            .first::<DeltaHit>(None)
            .await?
        {
            if can_use_delta(Some(hash), &hit.base_artifact_hash, &hit.patch_format).is_ok() {
                update_type = "differential".into();
                patch_from_version = Some(hit.from_version);
            }
        }
    }

    Response::from_json(&UpdateCheckResponse {
        update_available: true,
        target_version: Some(selected.version),
        update_type: Some(update_type),
        release_id: Some(selected.release_id),
        manifest,
        patch_from_version,
        mandatory: Some(selected.mandatory),
        minimum_supported_version: selected.minimum_supported_version.clone(),
        server_time: now_iso(),
    })
}

pub async fn download_authorize(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let request_origin = req
        .url()
        .ok()
        .map(|u| u.origin().ascii_serialization())
        .filter(|s| s != "null");
    let body: DownloadAuthorizeRequest = req.json().await?;
    let activation_id = body.activation_id.trim();
    let release_file_id = body.release_file_id.trim();
    if activation_id.is_empty() || release_file_id.is_empty() {
        return Response::error("activation_id and release_file_id required", 400);
    }

    let authz = match authorize_context(&db, activation_id, None).await? {
        Ok(a) => a,
        Err(e) => return Response::error(e.to_string(), delivery_status(e)),
    };

    #[derive(Deserialize)]
    struct FileRow {
        id: String,
        release_id: String,
        object_key: String,
        sha256: String,
        file_name: String,
        file_size: f64,
        version: String,
        status: String,
        platform: String,
        architecture: String,
        channel_code: String,
        product_id: String,
        requires_update_entitlement: Option<f64>,
        rollout_percentage: Option<f64>,
    }

    let file = db
        .prepare(
            "SELECT f.id, f.release_id, f.object_key, f.sha256, f.file_name, f.file_size,
                    r.version, r.status, r.platform, r.architecture, r.product_id,
                    c.channel_code, r.requires_update_entitlement,
                    (SELECT rollout_percentage FROM release_rollouts rr
                     WHERE rr.release_id = r.id AND rr.status = 'active'
                     ORDER BY rr.created_at DESC LIMIT 1) as rollout_percentage
             FROM release_files f
             JOIN releases r ON r.id = f.release_id
             JOIN release_channels c ON c.id = r.channel_id
             WHERE f.id = ?1",
        )
        .bind(&[release_file_id.into()])?
        .first::<FileRow>(None)
        .await?;

    let Some(file) = file else {
        return Response::error(DeliveryError::FileNotFound.to_string(), 404);
    };
    if file.product_id != authz.input.product_id {
        return Response::error(DeliveryError::ReleaseUnavailable.to_string(), 404);
    }

    let release = CandidateRelease {
        release_id: file.release_id.clone(),
        version: file.version,
        status: ReleaseStatus::parse(&file.status).unwrap_or(ReleaseStatus::Archived),
        platform: file.platform,
        architecture: file.architecture,
        channel_code: file.channel_code.clone(),
        requires_update_entitlement: file
            .requires_update_entitlement
            .map(|v| v as i64 != 0)
            .unwrap_or(true),
        rollout_percentage: file.rollout_percentage.map(|v| v as i32).unwrap_or(100),
        mandatory: false,
        minimum_supported_version: None,
        channel_active: true,
    };

    let mut input = eligibility_ref(&authz.input);
    input.product_matches = true;
    input.requested_platform = &release.platform;
    input.requested_architecture = &release.architecture;
    input.requested_channel = &release.channel_code;

    if let Err(e) = assert_download_allowed(&input, &release, true) {
        return Response::error(e.to_string(), delivery_status(e));
    }

    if (file.file_size as u64) > MAX_DOWNLOAD_PROXY_BYTES {
        // Still allow presign; worker-mode token path refuses oversized later.
    }

    let expires_at_ms = now_ms() + (DEFAULT_DOWNLOAD_TTL_SECS as i64) * 1000;
    let expires_at = format!("{expires_at_ms}");
    let now_unix = now_ms() / 1000;

    let access = env_str(&ctx.env, "R2_ACCESS_KEY_ID");
    let secret = env_str(&ctx.env, "R2_SECRET_ACCESS_KEY");
    let account = env_str(&ctx.env, "R2_ACCOUNT_ID");
    let bucket =
        env_str(&ctx.env, "R2_BUCKET_NAME").unwrap_or_else(|| "softmanager-poc-artifacts".into());

    let allow_worker_proxy = env_flag(&ctx.env, "ALLOW_WORKER_DOWNLOAD_PROXY");

    if let (Some(ak), Some(sk), Some(acct)) = (access, secret, account) {
        let url = presign_r2_url(
            &R2PresignConfig {
                access_key_id: &ak,
                secret_access_key: &sk,
                account_id: &acct,
                bucket: &bucket,
                region: "auto",
            },
            "GET",
            &file.object_key,
            None,
            now_unix,
            DEFAULT_DOWNLOAD_TTL_SECS as u32,
        )
        .map_err(Error::RustError)?;
        return Response::from_json(&DownloadAuthorizeResponse {
            release_file_id: file.id,
            download_url: url,
            expires_at,
            sha256: file.sha256,
            file_name: Some(file.file_name),
        });
    }

    // Production path is always R2 presigned GET. Worker streaming is opt-in for local/PoC only.
    if !allow_worker_proxy {
        return Response::error(
            "DOWNLOAD_UNAVAILABLE: configure R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, and R2_ACCOUNT_ID for direct R2 downloads",
            503,
        );
    }

    // Worker-mode (ALLOW_WORKER_DOWNLOAD_PROXY=1): opaque token → GET /api/v1/updates/download/:token.
    let token = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
    let token_hash = sha256_hex(token.as_bytes());
    let id = new_id();
    let now = now_iso();
    db.prepare(
        "INSERT INTO download_tokens (
            id, token_hash, activation_id, release_file_id, object_key, expires_at, created_at
         ) VALUES (?1,?2,?3,?4,?5,?6,?7)",
    )
    .bind(&[
        id.into(),
        token_hash.into(),
        authz.input.activation_id.into(),
        file.id.clone().into(),
        file.object_key.into(),
        expires_at.clone().into(),
        now.into(),
    ])?
    .run()
    .await?;

    let base =
        request_origin.unwrap_or_else(|| "https://softmanager-api.technoware.workers.dev".into());
    let url = format!("{base}/api/v1/updates/download/{token}");
    Response::from_json(&DownloadAuthorizeResponse {
        release_file_id: file.id,
        download_url: url,
        expires_at,
        sha256: file.sha256,
        file_name: Some(file.file_name),
    })
}

pub async fn download_with_token(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let token = ctx.param("token").cloned().unwrap_or_default();
    if token.is_empty() {
        return Response::error(DeliveryError::TokenInvalid.to_string(), 404);
    }
    let token_hash = sha256_hex(token.as_bytes());

    #[derive(Deserialize)]
    struct Tok {
        object_key: String,
        expires_at: String,
        file_name: Option<String>,
    }
    let row = db
        .prepare(
            "SELECT t.object_key, t.expires_at, f.file_name
             FROM download_tokens t
             LEFT JOIN release_files f ON f.id = t.release_file_id
             WHERE t.token_hash = ?1",
        )
        .bind(&[token_hash.into()])?
        .first::<Tok>(None)
        .await?;
    let Some(row) = row else {
        return Response::error(DeliveryError::TokenInvalid.to_string(), 404);
    };
    let exp = parse_ms(&row.expires_at).unwrap_or(0);
    if exp < now_ms() {
        return Response::error(DeliveryError::TokenInvalid.to_string(), 404);
    }

    let bucket = ctx.env.bucket("ARTIFACTS")?;
    let object = bucket
        .get(&row.object_key)
        .execute()
        .await?
        .ok_or_else(|| Error::RustError("object missing".into()))?;
    let size = object.size();
    if size > MAX_DOWNLOAD_PROXY_BYTES {
        return Response::error("object too large for worker download mode", 413);
    }
    let body = object
        .body()
        .ok_or_else(|| Error::RustError("missing body".into()))?;
    let bytes = body.bytes().await?;

    let headers = Headers::new();
    headers.set("content-type", "application/octet-stream")?;
    if let Some(name) = row.file_name {
        headers.set(
            "content-disposition",
            &format!("attachment; filename=\"{name}\""),
        )?;
    }
    let _ = req.method();

    Ok(Response::from_bytes(bytes)?.with_headers(headers))
}

pub async fn report_update_result(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: UpdateResultRequest = req.json().await?;
    let activation_id = body.activation_id.trim();
    if activation_id.is_empty() || body.release_id.trim().is_empty() {
        return Response::error("activation_id and release_id required", 400);
    }
    let authz = match authorize_context(&db, activation_id, None).await? {
        Ok(a) => a,
        Err(e) => return Response::error(e.to_string(), delivery_status(e)),
    };

    #[derive(Deserialize)]
    struct Lic {
        license_id: String,
    }
    let lic = db
        .prepare("SELECT license_id FROM license_activations WHERE id = ?1")
        .bind(&[authz.input.activation_id.clone().into()])?
        .first::<Lic>(None)
        .await?
        .map(|r| r.license_id)
        .unwrap_or_default();

    let now = now_iso();
    let detail = format!(
        "{}|{}|{}|{}|{}",
        body.release_id,
        body.result,
        body.from_version.clone().unwrap_or_default(),
        body.to_version.clone().unwrap_or_default(),
        body.error_code.clone().unwrap_or_default()
    );
    let _ = db
        .prepare(
            "INSERT INTO license_events (id, license_id, activation_id, event_type, event_result, created_at)
             VALUES (?1,?2,?3,'update.result',?4,?5)",
        )
        .bind(&[
            new_id().into(),
            lic.into(),
            authz.input.activation_id.into(),
            detail.into(),
            now.into(),
        ])?
        .run()
        .await;

    Response::from_json(&UpdateResultResponse { accepted: true })
}
