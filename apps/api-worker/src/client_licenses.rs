//! Client license activate / validate / deactivate (Phase 7).
//! Signed leases are placeholder until Phase 8.

use api_contracts::{
    ActivateLicenseRequest, ActivateLicenseResponse, DeactivateLicenseRequest,
    DeactivateLicenseResponse, LeaseClaims, SignedLease, ValidateLicenseRequest,
    ValidateLicenseResponse,
};
use auth_core::new_session_token;
use licensing_core::{
    decide_activation, hash_license_key, license_allows_activation, seat_overflow,
    ActivationDecision, LicenseStatus, LicenseType,
};
use serde::Deserialize;
use worker::*;

const DEFAULT_DEV_PEPPER: &str = "softmanager-dev-pepper-change-me";
const ATTEMPT_WINDOW_MS: i64 = 15 * 60 * 1000;
const ATTEMPT_MAX_FAILURES: i64 = 20;
const LEASE_TTL_MS: i64 = 24 * 60 * 60 * 1000;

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

fn pepper(env: &Env) -> Vec<u8> {
    env.secret("LICENSE_KEY_PEPPER")
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var("LICENSE_KEY_PEPPER").ok().map(|v| v.to_string()))
        .unwrap_or_else(|| DEFAULT_DEV_PEPPER.to_string())
        .into_bytes()
}

fn parse_ms(raw: &str) -> Option<i64> {
    // Non-numeric seed timestamps (ISO) are treated as unbounded.
    raw.parse::<i64>().ok()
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
    let cutoff = format!("{}", now_ms() - ATTEMPT_WINDOW_MS);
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

fn placeholder_lease(
    license_id: &str,
    activation_id: &str,
    product_code: &str,
    device_id: &str,
) -> SignedLease {
    let now = now_iso();
    let exp = format!("{}", now_ms() + LEASE_TTL_MS);
    SignedLease {
        claims: LeaseClaims {
            lease_id: new_id(),
            license_id: license_id.into(),
            activation_id: activation_id.into(),
            product_code: product_code.into(),
            device_id: device_id.into(),
            issued_at: now.clone(),
            not_before: now,
            expires_at: exp,
            features: vec![],
            updates_until: None,
            allowed_channels: vec!["stable".into()],
            signing_key_id: "pending-phase8".into(),
        },
        signature: String::new(),
        encoding: "unsigned-pending-phase8".into(),
    }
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
    product_code: String,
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
                l.activation_limit, p.product_code
         FROM licenses l
         JOIN products p ON p.id = l.product_id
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

    let key_hash = hash_license_key(&pepper(&ctx.env), body.license_key.trim());
    let Some(lic) = lookup_license(&db, &key_hash, body.product_code.0.trim()).await? else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };

    let Some(status) = LicenseStatus::parse(&lic.status) else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };
    let Some(ltype) = LicenseType::parse(&lic.license_type) else {
        let _ = record_attempt(&db, fp, false).await;
        return invalid_license();
    };

    let now = now_ms();
    if license_allows_activation(
        status,
        ltype,
        now,
        parse_ms(&lic.starts_at),
        lic.expires_at.as_deref().and_then(parse_ms),
    )
    .is_err()
    {
        let _ = record_attempt(&db, fp, false).await;
        let _ = record_event(&db, &lic.id, None, "activation.denied", "license_not_valid").await;
        return invalid_license();
    }

    let limit = lic.activation_limit.map(|v| v as i64);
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
                    activated_at, last_validated_at, created_at, updated_at
                 )
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'active', ?10, ?10, ?10, ?10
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

    let lease = placeholder_lease(&lic.id, &activation_id, &lic.product_code, device_id);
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
    }

    let row = db
        .prepare(
            "SELECT a.id, a.license_id, a.device_id, a.status,
                    l.status as license_status, l.license_type, l.starts_at, l.expires_at,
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
    if license_allows_activation(
        status,
        ltype,
        now_ms(),
        parse_ms(&row.starts_at),
        row.expires_at.as_deref().and_then(parse_ms),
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

    let lease = placeholder_lease(&row.license_id, &row.id, &row.product_code, &row.device_id);
    Response::from_json(&ValidateLicenseResponse {
        activation_id: row.id,
        status: "active".into(),
        lease,
        server_time: now_s,
        next_validation_after: Some(format!("{}", now_ms() + LEASE_TTL_MS / 2)),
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
