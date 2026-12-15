//! Client license activate / validate / deactivate (Phase 7+) with signed leases.

use api_contracts::{
    ActivateLicenseRequest, ActivateLicenseResponse, DeactivateLicenseRequest,
    DeactivateLicenseResponse, ValidateLicenseRequest, ValidateLicenseResponse,
};
use auth_core::new_session_token;
use licensing_core::{
    decide_activation, hash_license_key, license_allows_activation_with_grace, seat_overflow,
    ActivationDecision, LicenseStatus, LicenseType,
};
use serde::Deserialize;
use worker::*;

use crate::lease_signing::{
    ensure_public_key_registered, load_lease_extras, load_signer, mint_lease_with_extras,
};
use crate::secrets::license_key_pepper;
use crate::timefmt::{now_iso, now_ms, parse_ms};

const ATTEMPT_WINDOW_MS: i64 = 15 * 60 * 1000;
const ATTEMPT_MAX_FAILURES: i64 = 20;
const LEASE_TTL_MS: i64 = 24 * 60 * 60 * 1000;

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

fn pepper(env: &Env) -> Result<Vec<u8>> {
    license_key_pepper(env)
}

fn invalid_license() -> Result<Response> {
    // Uniform response — do not reveal whether the key exists.
    Response::error("LICENSE_INVALID", 401)
}

fn limit_response() -> Result<Response> {
    Response::error("ACTIVATION_LIMIT", 409)
}

fn rate_limited() -> Result<Response> {
    Response::error("RATE_LIMITED", 429)
}

async fn record_attempt(db: &D1Database, fingerprint: &str, success: bool) -> Result<()> {
    db.prepare(
        "INSERT INTO activation_attempts (id, fingerprint_hash, success, created_at)
         VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(&[
        new_id().into(),
        fingerprint.into(),
        if success { 1.0f64 } else { 0.0f64 }.into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

async fn too_many_failures(db: &D1Database, fingerprint: &str) -> Result<bool> {
    // created_at is ISO-8601; compare against ISO cutoff (not raw millis).
    let cutoff = crate::timefmt::ms_to_iso(now_ms() - ATTEMPT_WINDOW_MS);
    #[derive(Deserialize)]
    struct CountRow {
        c: f64,
    }
    let row = db
        .prepare(
            "SELECT COUNT(*) as c FROM activation_attempts
             WHERE fingerprint_hash = ?1 AND success = 0 AND created_at >= ?2",
        )
        .bind(&[fingerprint.into(), cutoff.into()])?
        .first::<CountRow>(None)
        .await?;
    Ok(row
        .map(|r| r.c as i64 >= ATTEMPT_MAX_FAILURES)
        .unwrap_or(false))
}

async fn record_event(
    db: &D1Database,
    license_id: &str,
    activation_id: Option<&str>,
    event_type: &str,
    result: &str,
) -> Result<()> {
    if let Some(aid) = activation_id {
        db.prepare(
            "INSERT INTO license_events (id, license_id, activation_id, event_type, event_result, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(&[
            new_id().into(),
            license_id.into(),
            aid.into(),
            event_type.into(),
            result.into(),
            now_iso().into(),
        ])?
        .run()
        .await?;
    } else {
        db.prepare(
            "INSERT INTO license_events (id, license_id, activation_id, event_type, event_result, created_at)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5)",
        )
        .bind(&[
            new_id().into(),
            license_id.into(),
            event_type.into(),
            result.into(),
            now_iso().into(),
        ])?
        .run()
        .await?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct LicenseLookup {
    id: String,
    product_id: String,
    license_type: String,
    status: String,
    starts_at: String,
    expires_at: Option<String>,
    activation_limit: Option<f64>,
    #[serde(default)]
    user_limit: Option<f64>,
    #[serde(default)]
    grace_days: Option<f64>,
    product_code: String,
    #[serde(default)]
    customer_email: Option<String>,
}

fn normalize_email(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

fn email_required() -> Result<Response> {
    Response::error("EMAIL_REQUIRED", 400)
}

#[derive(Deserialize)]
struct ActivationRow {
    id: String,
    #[allow(dead_code)]
    license_id: String,
    #[allow(dead_code)]
    product_id: String,
    #[allow(dead_code)]
    device_id: String,
    #[allow(dead_code)]
    status: String,
}

async fn lookup_license(
    db: &D1Database,
    key_hash: &str,
    product_code: &str,
) -> Result<Option<LicenseLookup>> {
    db.prepare(
        "SELECT l.id, l.product_id, l.license_type, l.status, l.starts_at, l.expires_at,
                l.activation_limit, l.user_limit, l.grace_days, p.product_code,
                NULLIF(TRIM(c.email), '') AS customer_email
         FROM licenses l
         JOIN products p ON p.id = l.product_id
         JOIN customers c ON c.id = l.customer_id
         WHERE l.license_key_hash = ?1 AND UPPER(p.product_code) = UPPER(?2)",
    )
    .bind(&[key_hash.into(), product_code.into()])?
    .first::<LicenseLookup>(None)
    .await
}

pub async fn activate(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: ActivateLicenseRequest = req.json().await?;
    let fp = body.device.fingerprint_hash.trim();
    if body.device.device_id.trim().is_empty()
        || fp.is_empty()
        || body.license_key.trim().is_empty()
    {
        return Response::error("validation failed", 400);
    }
    if too_many_failures(&db, fp).await? {
        return rate_limited();
    }

    let key_hash = hash_license_key(&pepper(&ctx.env)?, body.license_key.trim());
    let Some(lic) = lookup_license(&db, &key_hash, body.product_code.0.trim()).await? else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };

    // When the customer record has an email, activation must supply the same address.
    let registered = lic
        .customer_email
        .as_deref()
        .map(normalize_email)
        .filter(|s| !s.is_empty());
    if let Some(expected) = registered {
        let provided = body
            .email
            .as_deref()
            .map(normalize_email)
            .filter(|s| !s.is_empty());
        let Some(provided) = provided else {
            let _ = record_attempt(&db, fp, false).await;
            return email_required();
        };
        if provided != expected {
            let _ = record_attempt(&db, fp, false).await;
            let _ = record_event(&db, &lic.id, None, "activation.denied", "email_mismatch").await;
            return invalid_license();
        }
    }

    let Some(status) = LicenseStatus::parse(&lic.status) else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };
    let Some(ltype) = LicenseType::parse(&lic.license_type) else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };

    let now = now_ms();
    let grace_ms = (lic.grace_days.unwrap_or(0.0) as i64).saturating_mul(24 * 60 * 60 * 1000);
    if license_allows_activation_with_grace(
        status,
        ltype,
        now,
        parse_ms(&lic.starts_at),
        lic.expires_at.as_deref().and_then(parse_ms),
        grace_ms,
    )
    .is_err()
    {
        let _ = record_attempt(&db, fp, false).await;
        let _ = record_event(&db, &lic.id, None, "activation.denied", "license_not_valid").await;
        return invalid_license();
    }

    let user_id = body
        .user_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    if ltype == LicenseType::UserLimited {
        let Some(uid) = user_id else {
            return Response::error("user_id required", 400);
        };
        if user_limit_reached(&db, &lic.id, lic.user_limit.map(|v| v as i64), uid).await? {
            let _ = record_attempt(&db, fp, false).await;
            return limit_response();
        }
    }

    let limit = if ltype == LicenseType::Concurrent {
        None
    } else {
        lic.activation_limit.map(|v| v as i64)
    };
    let device_id = body.device.device_id.trim();

    #[derive(Deserialize)]
    struct CountRow {
        c: f64,
    }
    let active_count = db
        .prepare(
            "SELECT COUNT(*) as c FROM license_activations
             WHERE license_id = ?1 AND status = 'active'",
        )
        .bind(&[lic.id.clone().into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0);

    let existing_active = db
        .prepare(
            "SELECT id, license_id, product_id, device_id, status FROM license_activations
             WHERE license_id = ?1 AND device_id = ?2 AND status = 'active' LIMIT 1",
        )
        .bind(&[lic.id.clone().into(), device_id.into()])?
        .first::<ActivationRow>(None)
        .await?;

    let existing_deactivated = if existing_active.is_none() {
        db.prepare(
            "SELECT id, license_id, product_id, device_id, status FROM license_activations
             WHERE license_id = ?1 AND device_id = ?2 AND status = 'deactivated'
             ORDER BY deactivated_at DESC LIMIT 1",
        )
        .bind(&[lic.id.clone().into(), device_id.into()])?
        .first::<ActivationRow>(None)
        .await?
    } else {
        None
    };

    let decision = decide_activation(
        limit,
        active_count,
        existing_active.is_some(),
        existing_deactivated.is_some(),
    );

    let now_s = now_iso();
    let activation_id = match decision {
        ActivationDecision::LimitReached => {
            let _ = record_attempt(&db, fp, false).await;
            let _ = record_event(&db, &lic.id, None, "activation.denied", "limit").await;
            return limit_response();
        }
        ActivationDecision::IdempotentReactivate => {
            let row = existing_active.expect("flag set");
            db.prepare(
                "UPDATE license_activations SET last_validated_at = ?1, updated_at = ?1,
                    device_fingerprint_hash = ?2, device_name = ?3, os = ?4, architecture = ?5,
                    software_version = ?6
                 WHERE id = ?7",
            )
            .bind(&[
                now_s.clone().into(),
                fp.into(),
                body.device.name.clone().unwrap_or_default().into(),
                body.device.os.clone().unwrap_or_default().into(),
                body.device.architecture.clone().unwrap_or_default().into(),
                body.application_version.clone().unwrap_or_default().into(),
                row.id.clone().into(),
            ])?
            .run()
            .await?;
            row.id
        }
        ActivationDecision::ReactivateDeactivated => {
            let row = existing_deactivated.expect("flag set");
            db.prepare(
                "UPDATE license_activations SET status = 'active', activated_at = ?1,
                    last_validated_at = ?1, deactivated_at = NULL, updated_at = ?1,
                    device_fingerprint_hash = ?2, device_name = ?3, os = ?4, architecture = ?5,
                    software_version = ?6
                 WHERE id = ?7 AND (
                   SELECT COUNT(*) FROM license_activations
                   WHERE license_id = ?8 AND status = 'active'
                 ) < COALESCE(?9, 1000000)",
            )
            .bind(&[
                now_s.clone().into(),
                fp.into(),
                body.device.name.clone().unwrap_or_default().into(),
                body.device.os.clone().unwrap_or_default().into(),
                body.device.architecture.clone().unwrap_or_default().into(),
                body.application_version.clone().unwrap_or_default().into(),
                row.id.clone().into(),
                lic.id.clone().into(),
                (limit.unwrap_or(1_000_000) as f64).into(),
            ])?
            .run()
            .await?;
            let became_active = db
                .prepare("SELECT id FROM license_activations WHERE id = ?1 AND status = 'active'")
                .bind(&[row.id.clone().into()])?
                .first::<IdOnly>(None)
                .await?;
            if became_active.is_none() {
                let _ = record_attempt(&db, fp, false).await;
                return limit_response();
            }
            let after = count_active(&db, &lic.id).await?;
            if seat_overflow(limit, after) {
                db.prepare(
                    "UPDATE license_activations SET status = 'deactivated', deactivated_at = ?1, updated_at = ?1
                     WHERE id = ?2",
                )
                .bind(&[now_s.clone().into(), row.id.clone().into()])?
                .run()
                .await?;
                let _ = record_attempt(&db, fp, false).await;
                return limit_response();
            }
            row.id
        }
        ActivationDecision::AllocateNew => {
            let id = new_id();
            db.prepare(
                "INSERT INTO license_activations (
                    id, license_id, product_id, device_id, device_fingerprint_hash,
                    device_name, os, architecture, software_version, status,
                    activated_at, last_validated_at, created_at, updated_at, user_id
                 )
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'active', ?10, ?10, ?10, ?10, NULLIF(?12, '')
                 WHERE (
                   SELECT COUNT(*) FROM license_activations
                   WHERE license_id = ?2 AND status = 'active'
                 ) < COALESCE(?11, 1000000)",
            )
            .bind(&[
                id.clone().into(),
                lic.id.clone().into(),
                lic.product_id.clone().into(),
                device_id.into(),
                fp.into(),
                body.device.name.clone().unwrap_or_default().into(),
                body.device.os.clone().unwrap_or_default().into(),
                body.device.architecture.clone().unwrap_or_default().into(),
                body.application_version.clone().unwrap_or_default().into(),
                now_s.clone().into(),
                (limit.unwrap_or(1_000_000) as f64).into(),
                user_id.unwrap_or("").into(),
            ])?
            .run()
            .await?;
            let created = db
                .prepare("SELECT id FROM license_activations WHERE id = ?1")
                .bind(&[id.clone().into()])?
                .first::<IdOnly>(None)
                .await?;
            if created.is_none() {
                let _ = record_attempt(&db, fp, false).await;
                return limit_response();
            }
            let after = count_active(&db, &lic.id).await?;
            if seat_overflow(limit, after) {
                db.prepare(
                    "UPDATE license_activations SET status = 'deactivated', deactivated_at = ?1, updated_at = ?1
                     WHERE id = ?2",
                )
                .bind(&[now_s.clone().into(), id.clone().into()])?
                .run()
                .await?;
                let _ = record_attempt(&db, fp, false).await;
                return limit_response();
            }
            id
        }
    };

    let _ = record_attempt(&db, fp, true).await;
    let _ = record_event(
        &db,
        &lic.id,
        Some(&activation_id),
        "activation.ok",
        "activated",
    )
    .await;

    if ltype == LicenseType::Concurrent
        && !touch_session(
            &db,
            &lic.id,
            &activation_id,
            device_id,
            user_id,
            lic.activation_limit.map(|v| v as i64),
        )
        .await?
    {
        let _ = record_attempt(&db, fp, false).await;
        return limit_response();
    }

    let signer = load_signer(&ctx.env)?;
    let _ = ensure_public_key_registered(&db, &signer).await;
    // Lease claim times are epoch-millis strings (shared SDK test vectors + C#/Go/C++).
    let lease_now = format!("{now}");
    let exp = format!("{}", now + LEASE_TTL_MS);
    let extras = load_lease_extras(&db, &lic.id).await?;
    let lease = mint_lease_with_extras(
        &signer,
        &lic.id,
        &activation_id,
        &lic.product_code,
        device_id,
        &lease_now,
        &exp,
        &extras,
    )?;
    Response::from_json(&ActivateLicenseResponse {
        activation_id,
        license_id: lic.id,
        product_code: domain::ProductCode(lic.product_code),
        status: "active".into(),
        lease,
        server_time: now_s.clone(),
        next_validation_after: Some(format!("{}", now + LEASE_TTL_MS / 2)),
    })
}

#[derive(Deserialize)]
struct IdOnly {
    #[allow(dead_code)]
    id: String,
}

async fn user_limit_reached(
    db: &D1Database,
    license_id: &str,
    user_limit: Option<i64>,
    user_id: &str,
) -> Result<bool> {
    let Some(limit) = user_limit else {
        return Ok(false);
    };
    #[derive(Deserialize)]
    struct CountRow {
        c: f64,
    }
    let already = db
        .prepare(
            "SELECT COUNT(*) as c FROM license_activations
             WHERE license_id = ?1 AND status = 'active' AND user_id = ?2",
        )
        .bind(&[license_id.into(), user_id.into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0);
    if already > 0 {
        return Ok(false);
    }
    let distinct = db
        .prepare(
            "SELECT COUNT(DISTINCT user_id) as c FROM license_activations
             WHERE license_id = ?1 AND status = 'active' AND user_id IS NOT NULL AND user_id != ''",
        )
        .bind(&[license_id.into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0);
    Ok(distinct >= limit)
}

async fn touch_session(
    db: &D1Database,
    license_id: &str,
    activation_id: &str,
    device_id: &str,
    user_id: Option<&str>,
    session_limit: Option<i64>,
) -> Result<bool> {
    let now = now_iso();
    let idle_ms = 15 * 60 * 1000;
    let exp = crate::timefmt::add_ms_iso(&now, idle_ms);
    let _ = db
        .prepare("DELETE FROM license_sessions WHERE expires_at < ?1")
        .bind(&[now.clone().into()])?
        .run()
        .await;
    let existing = db
        .prepare("SELECT id FROM license_sessions WHERE license_id = ?1 AND device_id = ?2 LIMIT 1")
        .bind(&[license_id.into(), device_id.into()])?
        .first::<IdOnly>(None)
        .await?;
    if let Some(row) = existing {
        db.prepare(
            "UPDATE license_sessions SET last_heartbeat_at = ?1, expires_at = ?2, activation_id = ?3, user_id = NULLIF(?4,'')
             WHERE id = ?5",
        )
        .bind(&[
            now.clone().into(),
            exp.clone().into(),
            activation_id.into(),
            user_id.unwrap_or("").into(),
            row.id.into(),
        ])?
        .run()
        .await?;
    } else {
        db.prepare(
            "INSERT INTO license_sessions (id, license_id, activation_id, device_id, user_id, last_heartbeat_at, expires_at, created_at)
             VALUES (?1,?2,?3,?4,NULLIF(?5,''),?6,?7,?6)",
        )
        .bind(&[
            new_id().into(),
            license_id.into(),
            activation_id.into(),
            device_id.into(),
            user_id.unwrap_or("").into(),
            now.clone().into(),
            exp.into(),
        ])?
        .run()
        .await?;
    }
    let Some(limit) = session_limit else {
        return Ok(true);
    };
    #[derive(Deserialize)]
    struct CountRow {
        c: f64,
    }
    let n = db
        .prepare(
            "SELECT COUNT(*) as c FROM license_sessions WHERE license_id = ?1 AND expires_at >= ?2",
        )
        .bind(&[license_id.into(), now.into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0);
    Ok(n <= limit)
}

async fn count_active(db: &D1Database, license_id: &str) -> Result<i64> {
    #[derive(Deserialize)]
    struct CountRow {
        c: f64,
    }
    Ok(db
        .prepare(
            "SELECT COUNT(*) as c FROM license_activations
             WHERE license_id = ?1 AND status = 'active'",
        )
        .bind(&[license_id.into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0))
}

pub async fn validate(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: ValidateLicenseRequest = req.json().await?;
    let activation_id = body.activation_id.trim();
    if activation_id.is_empty() {
        return Response::error("validation failed", 400);
    }

    #[derive(Deserialize)]
    struct Row {
        id: String,
        license_id: String,
        device_id: String,
        status: String,
        license_status: String,
        license_type: String,
        starts_at: String,
        expires_at: Option<String>,
        product_code: String,
        #[serde(default)]
        grace_days: Option<f64>,
        #[serde(default)]
        activation_limit: Option<f64>,
        #[serde(default)]
        user_id: Option<String>,
    }

    let row = db
        .prepare(
            "SELECT a.id, a.license_id, a.device_id, a.status, a.user_id,
                    l.status as license_status, l.license_type, l.starts_at, l.expires_at,
                    l.grace_days, l.activation_limit,
                    p.product_code
             FROM license_activations a
             JOIN licenses l ON l.id = a.license_id
             JOIN products p ON p.id = a.product_id
             WHERE a.id = ?1",
        )
        .bind(&[activation_id.into()])?
        .first::<Row>(None)
        .await?;

    let Some(row) = row else {
        return invalid_license();
    };
    if row.status != "active" {
        return invalid_license();
    }
    let Some(status) = LicenseStatus::parse(&row.license_status) else {
        return invalid_license();
    };
    let Some(ltype) = LicenseType::parse(&row.license_type) else {
        return invalid_license();
    };
    let grace_ms = (row.grace_days.unwrap_or(0.0) as i64).saturating_mul(24 * 60 * 60 * 1000);
    if license_allows_activation_with_grace(
        status,
        ltype,
        now_ms(),
        parse_ms(&row.starts_at),
        row.expires_at.as_deref().and_then(parse_ms),
        grace_ms,
    )
    .is_err()
    {
        return invalid_license();
    }

    let now_s = now_iso();
    db.prepare(
        "UPDATE license_activations SET last_validated_at = ?1, updated_at = ?1,
            software_version = COALESCE(NULLIF(?2, ''), software_version)
         WHERE id = ?3",
    )
    .bind(&[
        now_s.clone().into(),
        body.application_version.clone().unwrap_or_default().into(),
        row.id.clone().into(),
    ])?
    .run()
    .await?;

    let _ = record_event(
        &db,
        &row.license_id,
        Some(&row.id),
        "validation.ok",
        "valid",
    )
    .await;

    if ltype == LicenseType::Concurrent {
        let uid = body
            .user_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or(row.user_id.as_deref());
        if !touch_session(
            &db,
            &row.license_id,
            &row.id,
            &row.device_id,
            uid,
            row.activation_limit.map(|v| v as i64),
        )
        .await?
        {
            return limit_response();
        }
    }

    let signer = load_signer(&ctx.env)?;
    let _ = ensure_public_key_registered(&db, &signer).await;
    let now_ms_v = now_ms();
    let lease_now = format!("{now_ms_v}");
    let exp = format!("{}", now_ms_v + LEASE_TTL_MS);
    let extras = load_lease_extras(&db, &row.license_id).await?;
    let lease = mint_lease_with_extras(
        &signer,
        &row.license_id,
        &row.id,
        &row.product_code,
        &row.device_id,
        &lease_now,
        &exp,
        &extras,
    )?;
    Response::from_json(&ValidateLicenseResponse {
        activation_id: row.id,
        status: "active".into(),
        lease,
        server_time: now_s,
        next_validation_after: Some(format!("{}", now_ms_v + LEASE_TTL_MS / 2)),
    })
}

pub async fn deactivate(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: DeactivateLicenseRequest = req.json().await?;
    let activation_id = body.activation_id.trim();
    if activation_id.is_empty() {
        return Response::error("validation failed", 400);
    }

    #[derive(Deserialize)]
    struct Row {
        id: String,
        license_id: String,
        status: String,
    }
    let row = db
        .prepare("SELECT id, license_id, status FROM license_activations WHERE id = ?1")
        .bind(&[activation_id.into()])?
        .first::<Row>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    if row.status != "active" {
        return Response::from_json(&DeactivateLicenseResponse {
            activation_id: row.id,
            status: "deactivated".into(),
            already_deactivated: true,
        });
    }
    let now_s = now_iso();
    db.prepare(
        "UPDATE license_activations SET status = 'deactivated', deactivated_at = ?1, updated_at = ?1
         WHERE id = ?2 AND status = 'active'",
    )
    .bind(&[now_s.into(), row.id.clone().into()])?
    .run()
    .await?;
    let _ = record_event(
        &db,
        &row.license_id,
        Some(&row.id),
        "deactivation.ok",
        body.reason.as_deref().unwrap_or("client"),
    )
    .await;

    Response::from_json(&DeactivateLicenseResponse {
        activation_id: row.id,
        status: "deactivated".into(),
        already_deactivated: false,
    })
}
