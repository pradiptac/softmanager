//! Admin license management APIs (Phase 6).

use api_contracts::{IssueLicenseRequest, IssueLicenseResponse, LicenseResponse};
use auth_core::new_session_token;
use licensing_core::{
    apply_transition, generate_license_key, hash_license_key, hint_from_key, LicenseStatus,
    LicenseTransition, LicenseType,
};
use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;

const DEFAULT_DEV_PEPPER: &str = "softmanager-dev-pepper-change-me";

fn now_iso() -> String {
    format!("{}", Date::now().as_millis())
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

async fn audit(db: &D1Database, admin_user_id: &str, action: &str, entity_id: &str) -> Result<()> {
    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
         VALUES (?1, ?2, ?3, 'license', ?4, ?5)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.into(),
        action.into(),
        entity_id.into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

#[derive(Deserialize)]
struct LicenseRow {
    id: String,
    license_key_hint: String,
    customer_id: String,
    product_id: String,
    license_type: String,
    status: String,
    activation_limit: Option<i64>,
    starts_at: String,
    expires_at: Option<String>,
    created_at: String,
    updated_at: String,
}

fn to_response(r: LicenseRow) -> LicenseResponse {
    LicenseResponse {
        id: domain::EntityId(r.id),
        license_key_hint: r.license_key_hint,
        customer_id: domain::EntityId(r.customer_id),
        product_id: domain::EntityId(r.product_id),
        license_type: r.license_type,
        status: r.status,
        activation_limit: r.activation_limit.map(|v| v as i32),
        starts_at: r.starts_at,
        expires_at: r.expires_at,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

pub async fn list_licenses(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let limit = url
        .query_pairs()
        .find(|(k, _)| k == "limit")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(50)
        .min(200);
    let offset = url
        .query_pairs()
        .find(|(k, _)| k == "offset")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(0);

    let rows = db
        .prepare(
            "SELECT id, license_key_hint, customer_id, product_id, license_type, status,
                    activation_limit, starts_at, expires_at, created_at, updated_at
             FROM licenses ORDER BY created_at DESC LIMIT ?1 OFFSET ?2",
        )
        .bind(&[(limit as f64).into(), (offset as f64).into()])?
        .all()
        .await?
        .results::<LicenseRow>()?;

    #[derive(Serialize)]
    struct List {
        items: Vec<LicenseResponse>,
    }
    Response::from_json(&List {
        items: rows.into_iter().map(to_response).collect(),
    })
}

pub async fn get_license(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let id = ctx.param("id").cloned().unwrap_or_default();
    let row = db
        .prepare(
            "SELECT id, license_key_hint, customer_id, product_id, license_type, status,
                    activation_limit, starts_at, expires_at, created_at, updated_at
             FROM licenses WHERE id = ?1",
        )
        .bind(&[id.into()])?
        .first::<LicenseRow>(None)
        .await?;
    match row {
        Some(r) => Response::from_json(&to_response(r)),
        None => Response::error("not found", 404),
    }
}

pub async fn issue_license(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: IssueLicenseRequest = req.json().await?;
    let Some(license_type) = LicenseType::parse(&body.license_type) else {
        return Response::error("invalid license_type", 400);
    };

    // Resolve product code prefix for key.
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
    #[derive(Deserialize)]
    struct IdRow {
        #[allow(dead_code)]
        id: String,
    }
    let customer_exists = db
        .prepare("SELECT id FROM customers WHERE id = ?1")
        .bind(&[body.customer_id.clone().into()])?
        .first::<IdRow>(None)
        .await?;
    if customer_exists.is_none() {
        return Response::error("customer not found", 404);
    }

    let plaintext =
        generate_license_key(&product.product_code).map_err(|e| Error::RustError(e.to_string()))?;
    let pepper_bytes = pepper(&ctx.env);
    let key_hash = hash_license_key(&pepper_bytes, &plaintext);
    let hint = hint_from_key(&plaintext);
    let id = new_id();
    let now = now_iso();
    let starts = body.starts_at.clone().unwrap_or_else(|| now.clone());
    let expires = body.expires_at.clone();
    let activation_limit = body.activation_limit.map(|v| v as f64);

    // license_plan_id / expires_at may be NULL — use empty sentinels then fix via SQL nulls.
    let plan_id = body.license_plan_id.clone().filter(|s| !s.is_empty());
    let exp = expires.clone().filter(|s| !s.is_empty());
    let seats = activation_limit.unwrap_or(1.0);

    if let Some(plan) = plan_id {
        db.prepare(
            "INSERT INTO licenses (
                id, license_key_hash, license_key_hint, customer_id, product_id, license_plan_id,
                license_type, status, issued_at, starts_at, expires_at, activation_limit, created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,'active',?8,?9,?10,?11,?8,?8)",
        )
        .bind(&[
            id.clone().into(),
            key_hash.clone().into(),
            hint.clone().into(),
            body.customer_id.clone().into(),
            body.product_id.clone().into(),
            plan.into(),
            license_type.as_str().into(),
            now.clone().into(),
            starts.clone().into(),
            exp.clone().unwrap_or_default().into(),
            seats.into(),
        ])?
        .run()
        .await?;
    } else {
        db.prepare(
            "INSERT INTO licenses (
                id, license_key_hash, license_key_hint, customer_id, product_id, license_plan_id,
                license_type, status, issued_at, starts_at, expires_at, activation_limit, created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,NULL,?6,'active',?7,?8,?9,?10,?7,?7)",
        )
        .bind(&[
            id.clone().into(),
            key_hash.into(),
            hint.clone().into(),
            body.customer_id.clone().into(),
            body.product_id.clone().into(),
            license_type.as_str().into(),
            now.clone().into(),
            starts.clone().into(),
            exp.clone().unwrap_or_default().into(),
            seats.into(),
        ])?
        .run()
        .await?;
    }

    // Normalize empty expires_at to NULL
    if exp.is_none() {
        db.prepare("UPDATE licenses SET expires_at = NULL WHERE id = ?1 AND expires_at = ''")
            .bind(&[id.clone().into()])?
            .run()
            .await?;
    }

    // Separate update entitlement when requested or for lifetime_usage_expiring_updates.
    if let Some(ends) = body.update_entitlement_ends_at.clone().or_else(|| {
        if matches!(
            license_type,
            LicenseType::LifetimeUsageExpiringUpdates | LicenseType::Perpetual
        ) {
            // Default 365 days from now if not provided — store as raw ms offset string for PoC.
            let ms = Date::now().as_millis() as i64 + 365 * 24 * 60 * 60 * 1000;
            Some(format!("{ms}"))
        } else {
            None
        }
    }) {
        let ue_id = new_id();
        db.prepare(
            "INSERT INTO update_entitlements (id, license_id, starts_at, ends_at, allowed_channels_json, status, created_at, updated_at)
             VALUES (?1,?2,?3,?4,'[\"stable\"]','active',?3,?3)",
        )
        .bind(&[
            ue_id.into(),
            id.clone().into(),
            starts.clone().into(),
            ends.into(),
        ])?
        .run()
        .await?;
    }

    let _ = audit(&db, &session.admin_user_id, "license.issue", &id).await;

    let res = Response::from_json(&IssueLicenseResponse {
        id: domain::EntityId(id),
        license_key: plaintext,
        license_key_hint: hint,
        status: "active".into(),
        issued_at: now,
    })?;
    Ok(res.with_status(201))
}

async fn transition_license(
    req: Request,
    ctx: RouteContext<()>,
    transition: LicenseTransition,
    audit_action: &str,
) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let row = db
        .prepare(
            "SELECT id, license_key_hint, customer_id, product_id, license_type, status,
                    activation_limit, starts_at, expires_at, created_at, updated_at
             FROM licenses WHERE id = ?1",
        )
        .bind(&[id.clone().into()])?
        .first::<LicenseRow>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    let Some(from) = LicenseStatus::parse(&row.status) else {
        return Response::error("invalid status", 500);
    };
    let next = match apply_transition(from, transition) {
        Ok(s) => s,
        Err(_) => return Response::error("illegal status transition", 409),
    };
    let now = now_iso();
    db.prepare("UPDATE licenses SET status = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[next.as_str().into(), now.clone().into(), id.clone().into()])?
        .run()
        .await?;
    let _ = audit(&db, &session.admin_user_id, audit_action, &id).await;

    let updated = LicenseRow {
        status: next.as_str().into(),
        updated_at: now,
        ..row
    };
    Response::from_json(&to_response(updated))
}

pub async fn suspend_license(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition_license(req, ctx, LicenseTransition::Suspend, "license.suspend").await
}

pub async fn resume_license(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition_license(req, ctx, LicenseTransition::Resume, "license.resume").await
}

pub async fn revoke_license(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    transition_license(req, ctx, LicenseTransition::Revoke, "license.revoke").await
}

#[derive(Deserialize)]
struct RenewBody {
    #[serde(default)]
    expires_at: Option<String>,
    #[serde(default)]
    update_entitlement_ends_at: Option<String>,
}

pub async fn renew_license(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: RenewBody = req.json().await.unwrap_or(RenewBody {
        expires_at: None,
        update_entitlement_ends_at: None,
    });

    let row = db
        .prepare(
            "SELECT id, license_key_hint, customer_id, product_id, license_type, status,
                    activation_limit, starts_at, expires_at, created_at, updated_at
             FROM licenses WHERE id = ?1",
        )
        .bind(&[id.clone().into()])?
        .first::<LicenseRow>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    let Some(from) = LicenseStatus::parse(&row.status) else {
        return Response::error("invalid status", 500);
    };
    let next = match apply_transition(from, LicenseTransition::Renew) {
        Ok(s) => s,
        Err(_) => return Response::error("illegal status transition", 409),
    };
    let now = now_iso();
    let expires = body
        .expires_at
        .unwrap_or_else(|| row.expires_at.clone().unwrap_or_default());
    db.prepare("UPDATE licenses SET status = ?1, expires_at = ?2, updated_at = ?3 WHERE id = ?4")
        .bind(&[
            next.as_str().into(),
            expires.clone().into(),
            now.clone().into(),
            id.clone().into(),
        ])?
        .run()
        .await?;

    if let Some(ends) = body.update_entitlement_ends_at {
        // Extend latest update entitlement or insert.
        db.prepare(
            "UPDATE update_entitlements SET ends_at = ?1, status = 'active', updated_at = ?2
             WHERE license_id = ?3 AND id = (
               SELECT id FROM update_entitlements WHERE license_id = ?3 ORDER BY created_at DESC LIMIT 1
             )",
        )
        .bind(&[ends.clone().into(), now.clone().into(), id.clone().into()])?
        .run()
        .await?;
    }

    let _ = audit(&db, &session.admin_user_id, "license.renew", &id).await;
    let updated = LicenseRow {
        status: next.as_str().into(),
        expires_at: if expires.is_empty() {
            None
        } else {
            Some(expires)
        },
        updated_at: now,
        ..row
    };
    Response::from_json(&to_response(updated))
}
