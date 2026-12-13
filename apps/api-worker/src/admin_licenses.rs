//! Admin license management APIs.

use api_contracts::{IssueLicenseRequest, IssueLicenseResponse, LicenseResponse};
use auth_core::new_session_token;
use licensing_core::{
    apply_transition, generate_license_key, hash_license_key, hint_from_key, LicenseStatus,
    LicenseTransition, LicenseType,
};
use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;
use crate::expire_licenses;
use crate::timefmt::{add_days_iso, now_iso};

const DEFAULT_DEV_PEPPER: &str = "softmanager-dev-pepper-change-me";

fn now_iso_local() -> String {
    now_iso()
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

async fn audit(
    db: &D1Database,
    admin_user_id: &str,
    action: &str,
    entity_id: &str,
    before: Option<&str>,
    after: Option<&str>,
) -> Result<()> {
    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, before_json, after_json, created_at)
         VALUES (?1, ?2, ?3, 'license', ?4, NULLIF(?5, ''), NULLIF(?6, ''), ?7)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.into(),
        action.into(),
        entity_id.into(),
        before.unwrap_or("").into(),
        after.unwrap_or("").into(),
        now_iso_local().into(),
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
    #[serde(default)]
    license_plan_id: Option<String>,
    license_type: String,
    status: String,
    activation_limit: Option<i64>,
    #[serde(default)]
    user_limit: Option<i64>,
    #[serde(default)]
    grace_days: Option<i64>,
    starts_at: String,
    expires_at: Option<String>,
    created_at: String,
    updated_at: String,
}

const LICENSE_GET: &str = "SELECT id, license_key_hint, customer_id, product_id, license_plan_id,
        license_type, status, activation_limit, user_limit, grace_days,
        starts_at, expires_at, created_at, updated_at
     FROM licenses WHERE id = ?1";
const LICENSE_LIST: &str = "SELECT id, license_key_hint, customer_id, product_id, license_plan_id,
        license_type, status, activation_limit, user_limit, grace_days,
        starts_at, expires_at, created_at, updated_at
     FROM licenses ORDER BY created_at DESC LIMIT ?1 OFFSET ?2";

fn to_response(r: LicenseRow) -> LicenseResponse {
    LicenseResponse {
        id: domain::EntityId(r.id),
        license_key_hint: r.license_key_hint,
        customer_id: domain::EntityId(r.customer_id),
        product_id: domain::EntityId(r.product_id),
        license_plan_id: r.license_plan_id,
        license_type: r.license_type,
        status: r.status,
        activation_limit: r.activation_limit.map(|v| v as i32),
        user_limit: r.user_limit.map(|v| v as i32),
        grace_days: r.grace_days.map(|v| v as i32),
        starts_at: r.starts_at,
        expires_at: r.expires_at,
        update_ends_at: None,
        allowed_channels: None,
        features: None,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

async fn respond_license(db: &D1Database, id: &str) -> Result<Response> {
    let row = db
        .prepare(LICENSE_GET)
        .bind(&[id.into()])?
        .first::<LicenseRow>(None)
        .await?;
    match row {
        Some(r) => Response::from_json(&attach_entitlements(db, to_response(r)).await?),
        None => Response::error("not found", 404),
    }
}

async fn attach_entitlements(db: &D1Database, mut res: LicenseResponse) -> Result<LicenseResponse> {
    #[derive(Deserialize)]
    struct Ue {
        ends_at: Option<String>,
        allowed_channels_json: Option<String>,
    }
    if let Some(ue) = db
        .prepare(
            "SELECT ends_at, allowed_channels_json FROM update_entitlements
             WHERE license_id = ?1 ORDER BY created_at DESC LIMIT 1",
        )
        .bind(&[res.id.0.clone().into()])?
        .first::<Ue>(None)
        .await?
    {
        res.update_ends_at = ue.ends_at;
        res.allowed_channels = ue
            .allowed_channels_json
            .as_deref()
            .and_then(|s| serde_json::from_str(s).ok());
    }
    #[derive(Deserialize)]
    struct Feat {
        entitlement_code: String,
    }
    let feats = db
        .prepare(
            "SELECT entitlement_code FROM license_entitlements
             WHERE license_id = ?1 ORDER BY entitlement_code",
        )
        .bind(&[res.id.0.clone().into()])?
        .all()
        .await?
        .results::<Feat>()
        .unwrap_or_default();
    if !feats.is_empty() {
        res.features = Some(feats.into_iter().map(|f| f.entitlement_code).collect());
    }
    Ok(res)
}

#[derive(Deserialize)]
struct PlanRow {
    id: String,
    product_id: String,
    license_model: String,
    default_activation_limit: Option<i64>,
    default_user_limit: Option<i64>,
    default_duration_days: Option<i64>,
    #[serde(default)]
    grace_days: Option<i64>,
    #[serde(default)]
    configuration_json: Option<String>,
}

#[derive(Deserialize, Default)]
struct PlanConfig {
    #[serde(default)]
    updates_days: Option<i64>,
    #[serde(default)]
    allowed_channels: Option<Vec<String>>,
    #[serde(default)]
    features: Option<Vec<PlanFeature>>,
}

#[derive(Deserialize)]
struct PlanFeature {
    code: String,
    #[serde(default)]
    value: Option<serde_json::Value>,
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
        .prepare(LICENSE_LIST)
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
        .prepare(LICENSE_GET)
        .bind(&[id.into()])?
        .first::<LicenseRow>(None)
        .await?;
    match row {
        Some(r) => {
            let res = attach_entitlements(&db, to_response(r)).await?;
            Response::from_json(&res)
        }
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

    let mut plan: Option<PlanRow> = None;
    let mut cfg = PlanConfig::default();
    if let Some(pid) = body.license_plan_id.clone().filter(|s| !s.is_empty()) {
        plan = db
            .prepare(
                "SELECT id, product_id, license_model, default_activation_limit, default_user_limit,
                        default_duration_days, grace_days, configuration_json
                 FROM license_plans WHERE id = ?1",
            )
            .bind(&[pid.into()])?
            .first::<PlanRow>(None)
            .await?;
        let Some(p) = plan.as_ref() else {
            return Response::error("license plan not found", 404);
        };
        if p.product_id != body.product_id {
            return Response::error("license plan product mismatch", 400);
        }
        if let Some(raw) = p.configuration_json.as_deref() {
            cfg = serde_json::from_str(raw).unwrap_or_default();
        }
    }

    let type_str = if !body.license_type.trim().is_empty() {
        body.license_type.clone()
    } else {
        plan.as_ref()
            .map(|p| p.license_model.clone())
            .unwrap_or_default()
    };
    let Some(license_type) = LicenseType::parse(&type_str) else {
        return Response::error("invalid license_type", 400);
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
    let now = now_iso_local();
    let starts = body.starts_at.clone().unwrap_or_else(|| now.clone());

    let duration_days = plan.as_ref().and_then(|p| p.default_duration_days);
    let expires = body
        .expires_at
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| duration_days.map(|d| add_days_iso(&starts, d)));

    let seats = body.activation_limit.map(|v| v as f64).or_else(|| {
        plan.as_ref()
            .and_then(|p| p.default_activation_limit)
            .map(|v| v as f64)
    });
    let seats_bind = seats.unwrap_or(-1.0);
    let user_limit = body.user_limit.map(|v| v as f64).or_else(|| {
        plan.as_ref()
            .and_then(|p| p.default_user_limit)
            .map(|v| v as f64)
    });
    let user_bind = user_limit.unwrap_or(-1.0);
    let grace = body
        .grace_days
        .map(|v| v as f64)
        .or_else(|| plan.as_ref().and_then(|p| p.grace_days).map(|v| v as f64));
    let grace_bind = grace.unwrap_or(-1.0);
    let plan_id = plan.as_ref().map(|p| p.id.clone());
    let exp = expires.clone().unwrap_or_default();

    db.prepare(
        "INSERT INTO licenses (
            id, license_key_hash, license_key_hint, customer_id, product_id, license_plan_id,
            license_type, status, issued_at, starts_at, expires_at, activation_limit,
            user_limit, grace_days, created_at, updated_at
         ) VALUES (?1,?2,?3,?4,?5,NULLIF(?6,''),?7,'active',?8,?9,NULLIF(?10,''),NULLIF(?11,-1),NULLIF(?12,-1),NULLIF(?13,-1),?8,?8)",
    )
    .bind(&[
        id.clone().into(),
        key_hash.into(),
        hint.clone().into(),
        body.customer_id.clone().into(),
        body.product_id.clone().into(),
        plan_id.clone().unwrap_or_default().into(),
        license_type.as_str().into(),
        now.clone().into(),
        starts.clone().into(),
        exp.into(),
        seats_bind.into(),
        user_bind.into(),
        grace_bind.into(),
    ])?
    .run()
    .await?;

    let channels = body
        .allowed_channels
        .clone()
        .or(cfg.allowed_channels.clone())
        .unwrap_or_else(|| vec!["stable".into()]);
    let channels_json = serde_json::to_string(&channels).unwrap_or_else(|_| "[\"stable\"]".into());
    let update_ends = body
        .update_entitlement_ends_at
        .clone()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let days = cfg.updates_days.or(duration_days).unwrap_or(365);
            Some(add_days_iso(&starts, days))
        });
    let ue_id = new_id();
    db.prepare(
        "INSERT INTO update_entitlements (id, license_id, starts_at, ends_at, allowed_channels_json, status, created_at, updated_at)
         VALUES (?1,?2,?3,NULLIF(?4,''),?5,'active',?3,?3)",
    )
    .bind(&[
        ue_id.into(),
        id.clone().into(),
        starts.clone().into(),
        update_ends.clone().unwrap_or_default().into(),
        channels_json.into(),
    ])?
    .run()
    .await?;

    if let Some(features) = cfg.features {
        for f in features {
            let code = f.code.trim();
            if code.is_empty() {
                continue;
            }
            let value = f
                .value
                .map(|v| v.to_string())
                .unwrap_or_else(|| "true".into());
            let _ = db
                .prepare(
                    "INSERT INTO license_entitlements (id, license_id, entitlement_code, value_json, created_at)
                     VALUES (?1,?2,?3,?4,?5)",
                )
                .bind(&[
                    new_id().into(),
                    id.clone().into(),
                    code.into(),
                    value.into(),
                    now.clone().into(),
                ])?
                .run()
                .await;
        }
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "license.issue",
        &id,
        None,
        Some(&format!(
            r#"{{"license_type":"{type_str}","plan_id":"{}"}}"#,
            plan_id.unwrap_or_default()
        )),
    )
    .await;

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
        .prepare(LICENSE_GET)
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
    let now = now_iso_local();
    let before =
        serde_json::to_string(&serde_json::json!({"status": row.status})).unwrap_or_default();
    db.prepare("UPDATE licenses SET status = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[next.as_str().into(), now.clone().into(), id.clone().into()])?
        .run()
        .await?;
    let after =
        serde_json::to_string(&serde_json::json!({"status": next.as_str()})).unwrap_or_default();
    let _ = audit(
        &db,
        &session.admin_user_id,
        audit_action,
        &id,
        Some(&before),
        Some(&after),
    )
    .await;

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
        .prepare(LICENSE_GET)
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
    let now = now_iso_local();
    let mut duration_days: Option<i64> = None;
    if let Some(pid) = row.license_plan_id.clone().filter(|s| !s.is_empty()) {
        #[derive(Deserialize)]
        struct Days {
            default_duration_days: Option<i64>,
            configuration_json: Option<String>,
        }
        if let Some(p) = db
            .prepare(
                "SELECT default_duration_days, configuration_json FROM license_plans WHERE id = ?1",
            )
            .bind(&[pid.into()])?
            .first::<Days>(None)
            .await?
        {
            duration_days = p.default_duration_days;
            if duration_days.is_none() {
                if let Some(raw) = p.configuration_json.as_deref() {
                    let cfg: PlanConfig = serde_json::from_str(raw).unwrap_or_default();
                    duration_days = cfg.updates_days;
                }
            }
        }
    }
    let days = duration_days.unwrap_or(365);
    let base = row.expires_at.clone().unwrap_or_else(|| now.clone());
    let expires = body
        .expires_at
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| add_days_iso(&base, days));
    let update_ends = body
        .update_entitlement_ends_at
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| add_days_iso(&expires, 0));

    let before = serde_json::to_string(&serde_json::json!({
        "expires_at": row.expires_at,
        "status": row.status,
    }))
    .unwrap_or_default();

    db.prepare("UPDATE licenses SET status = ?1, expires_at = ?2, updated_at = ?3 WHERE id = ?4")
        .bind(&[
            next.as_str().into(),
            expires.clone().into(),
            now.clone().into(),
            id.clone().into(),
        ])?
        .run()
        .await?;

    let updated_ue = db
        .prepare(
            "UPDATE update_entitlements SET ends_at = ?1, status = 'active', updated_at = ?2
             WHERE license_id = ?3 AND id = (
               SELECT id FROM update_entitlements WHERE license_id = ?3 ORDER BY created_at DESC LIMIT 1
             )",
        )
        .bind(&[
            update_ends.clone().into(),
            now.clone().into(),
            id.clone().into(),
        ])?
        .run()
        .await?;
    let _ = updated_ue;

    let after = serde_json::to_string(&serde_json::json!({
        "expires_at": expires,
        "status": next.as_str(),
        "update_ends_at": update_ends,
    }))
    .unwrap_or_default();
    let _ = audit(
        &db,
        &session.admin_user_id,
        "license.renew",
        &id,
        Some(&before),
        Some(&after),
    )
    .await;
    let updated = LicenseRow {
        status: next.as_str().into(),
        expires_at: Some(expires),
        updated_at: now,
        ..row
    };
    let res = attach_entitlements(&db, to_response(updated)).await?;
    Response::from_json(&res)
}

#[derive(Deserialize)]
struct EntitlementsBody {
    #[serde(default)]
    features: Vec<PlanFeature>,
}

pub async fn replace_entitlements(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: EntitlementsBody = req.json().await?;
    let now = now_iso_local();
    db.prepare("DELETE FROM license_entitlements WHERE license_id = ?1")
        .bind(&[id.clone().into()])?
        .run()
        .await?;
    for f in body.features {
        let code = f.code.trim();
        if code.is_empty() {
            continue;
        }
        let value = f
            .value
            .map(|v| v.to_string())
            .unwrap_or_else(|| "true".into());
        db.prepare(
            "INSERT INTO license_entitlements (id, license_id, entitlement_code, value_json, created_at)
             VALUES (?1,?2,?3,?4,?5)",
        )
        .bind(&[
            new_id().into(),
            id.clone().into(),
            code.into(),
            value.into(),
            now.clone().into(),
        ])?
        .run()
        .await?;
    }
    let _ = audit(
        &db,
        &session.admin_user_id,
        "license.entitlements",
        &id,
        None,
        None,
    )
    .await;
    respond_license(&db, &id).await
}

#[derive(Deserialize)]
struct UpdateEntBody {
    #[serde(default)]
    ends_at: Option<String>,
    #[serde(default)]
    allowed_channels: Option<Vec<String>>,
    #[serde(default)]
    starts_at: Option<String>,
}

pub async fn patch_update_entitlement(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: UpdateEntBody = req.json().await?;
    let now = now_iso_local();
    let channels = body
        .allowed_channels
        .as_ref()
        .map(|c| serde_json::to_string(c).unwrap_or_else(|_| "[\"stable\"]".into()));
    let existing = db
        .prepare("SELECT id FROM update_entitlements WHERE license_id = ?1 ORDER BY created_at DESC LIMIT 1")
        .bind(&[id.clone().into()])?
        .first::<IdOnly>(None)
        .await?;
    if let Some(row) = existing {
        db.prepare(
            "UPDATE update_entitlements SET ends_at = COALESCE(NULLIF(?1,''), ends_at),
                starts_at = COALESCE(NULLIF(?2,''), starts_at),
                allowed_channels_json = COALESCE(NULLIF(?3,''), allowed_channels_json),
                status = 'active', updated_at = ?4
             WHERE id = ?5",
        )
        .bind(&[
            body.ends_at.clone().unwrap_or_default().into(),
            body.starts_at.clone().unwrap_or_default().into(),
            channels.clone().unwrap_or_default().into(),
            now.clone().into(),
            row.id.into(),
        ])?
        .run()
        .await?;
    } else {
        db.prepare(
            "INSERT INTO update_entitlements (id, license_id, starts_at, ends_at, allowed_channels_json, status, created_at, updated_at)
             VALUES (?1,?2,?3,NULLIF(?4,''),?5,'active',?3,?3)",
        )
        .bind(&[
            new_id().into(),
            id.clone().into(),
            body.starts_at.clone().unwrap_or_else(|| now.clone()).into(),
            body.ends_at.clone().unwrap_or_default().into(),
            channels.unwrap_or_else(|| "[\"stable\"]".into()).into(),
        ])?
        .run()
        .await?;
    }
    let _ = audit(
        &db,
        &session.admin_user_id,
        "license.update_entitlement",
        &id,
        None,
        None,
    )
    .await;
    respond_license(&db, &id).await
}

#[derive(Deserialize)]
struct IdOnly {
    id: String,
}

#[derive(Deserialize)]
struct TransferBody {
    customer_id: String,
}

pub async fn transfer_license(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: TransferBody = req.json().await?;
    if body.customer_id.trim().is_empty() {
        return Response::error("customer_id required", 400);
    }
    let row = db
        .prepare(LICENSE_GET)
        .bind(&[id.clone().into()])?
        .first::<LicenseRow>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    #[derive(Deserialize)]
    struct Exists {
        #[allow(dead_code)]
        id: String,
    }
    let dest = db
        .prepare("SELECT id FROM customers WHERE id = ?1")
        .bind(&[body.customer_id.clone().into()])?
        .first::<Exists>(None)
        .await?;
    if dest.is_none() {
        return Response::error("customer not found", 404);
    }
    let now = now_iso_local();
    let before = serde_json::to_string(&serde_json::json!({"customer_id": row.customer_id}))
        .unwrap_or_default();
    db.prepare("UPDATE licenses SET customer_id = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[
            body.customer_id.clone().into(),
            now.clone().into(),
            id.clone().into(),
        ])?
        .run()
        .await?;
    let after = serde_json::to_string(&serde_json::json!({"customer_id": body.customer_id}))
        .unwrap_or_default();
    let _ = audit(
        &db,
        &session.admin_user_id,
        "license.transfer",
        &id,
        Some(&before),
        Some(&after),
    )
    .await;
    let updated = LicenseRow {
        customer_id: body.customer_id,
        updated_at: now,
        ..row
    };
    Response::from_json(&to_response(updated))
}

pub async fn list_license_events(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let id = ctx.param("id").cloned().unwrap_or_default();
    #[derive(Deserialize, Serialize)]
    struct Ev {
        id: String,
        event_type: String,
        event_result: Option<String>,
        created_at: String,
        activation_id: Option<String>,
    }
    let events = db
        .prepare(
            "SELECT id, event_type, event_result, created_at, activation_id FROM license_events
             WHERE license_id = ?1 ORDER BY created_at DESC LIMIT 200",
        )
        .bind(&[id.clone().into()])?
        .all()
        .await?
        .results::<Ev>()?;
    #[derive(Deserialize, Serialize)]
    struct Aud {
        id: String,
        action: String,
        created_at: String,
        before_json: Option<String>,
        after_json: Option<String>,
    }
    let audits = db
        .prepare(
            "SELECT id, action, created_at, before_json, after_json FROM audit_logs
             WHERE entity_type = 'license' AND entity_id = ?1 ORDER BY created_at DESC LIMIT 200",
        )
        .bind(&[id.into()])?
        .all()
        .await?
        .results::<Aud>()?;
    #[derive(Serialize)]
    struct Out {
        events: Vec<Ev>,
        audit: Vec<Aud>,
    }
    Response::from_json(&Out {
        events,
        audit: audits,
    })
}

pub async fn expire_reconcile(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.write").await {
        return Ok(res);
    }
    let n = expire_licenses::expire_in_db(&db).await?;
    Response::from_json(&serde_json::json!({ "expired": n }))
}

pub async fn list_update_results(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let activation_id = url
        .query_pairs()
        .find(|(k, _)| k == "activation_id")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    #[derive(Deserialize, Serialize)]
    struct Row {
        id: String,
        license_id: String,
        activation_id: Option<String>,
        event_result: Option<String>,
        created_at: String,
    }
    let rows = if activation_id.is_empty() {
        db.prepare(
            "SELECT id, license_id, activation_id, event_result, created_at FROM license_events
             WHERE event_type = 'update.result' ORDER BY created_at DESC LIMIT 200",
        )
        .all()
        .await?
        .results::<Row>()?
    } else {
        db.prepare(
            "SELECT id, license_id, activation_id, event_result, created_at FROM license_events
             WHERE event_type = 'update.result' AND activation_id = ?1
             ORDER BY created_at DESC LIMIT 200",
        )
        .bind(&[activation_id.into()])?
        .all()
        .await?
        .results::<Row>()?
    };
    #[derive(Serialize)]
    struct List {
        items: Vec<Row>,
    }
    Response::from_json(&List { items: rows })
}
