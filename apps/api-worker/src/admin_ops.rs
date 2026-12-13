//! Operator admin APIs: license plans, product platforms, channels, administrators (Phase 25).
//! Never returns password hashes, MFA secrets, or private keys.

use auth_core::{hash_password, new_session_token, validate_password_strength};
use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;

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

async fn audit(
    db: &D1Database,
    admin_user_id: &str,
    action: &str,
    entity_type: &str,
    entity_id: &str,
) -> Result<()> {
    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.into(),
        action.into(),
        entity_type.into(),
        entity_id.into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

fn err(status: u16, code: &str, message: &str) -> Result<Response> {
    #[derive(Serialize)]
    struct Body<'a> {
        error: ErrBody<'a>,
    }
    #[derive(Serialize)]
    struct ErrBody<'a> {
        code: &'a str,
        message: &'a str,
        request_id: String,
        retryable: bool,
    }
    Ok(Response::from_json(&Body {
        error: ErrBody {
            code,
            message,
            request_id: new_id(),
            retryable: false,
        },
    })?
    .with_status(status))
}

// ——— License plans ———

#[derive(Deserialize, Serialize)]
pub struct LicensePlanRow {
    pub id: String,
    pub product_id: String,
    pub name: String,
    pub license_model: String,
    pub default_activation_limit: Option<i64>,
    pub default_user_limit: Option<i64>,
    pub default_duration_days: Option<i64>,
    #[serde(default)]
    pub grace_days: Option<i64>,
    #[serde(default)]
    pub configuration_json: Option<String>,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Deserialize)]
struct CreatePlanBody {
    product_id: String,
    name: String,
    license_model: String,
    default_activation_limit: Option<i64>,
    default_user_limit: Option<i64>,
    default_duration_days: Option<i64>,
    #[serde(default)]
    grace_days: Option<i64>,
    #[serde(default)]
    configuration_json: Option<String>,
    #[serde(default)]
    updates_days: Option<i64>,
    #[serde(default)]
    allowed_channels: Option<Vec<String>>,
    #[serde(default)]
    features: Option<serde_json::Value>,
}

const LICENSE_MODELS: &[&str] = &[
    "perpetual",
    "subscription",
    "trial",
    "lifetime_usage_expiring_updates",
    "device_limited",
    "user_limited",
    "concurrent",
];

pub async fn list_plans(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let product_id = url
        .query_pairs()
        .find(|(k, _)| k == "product_id")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();

    let rows = if product_id.is_empty() {
        db.prepare(
            "SELECT id, product_id, name, license_model, default_activation_limit,
                    default_user_limit, default_duration_days, grace_days, configuration_json,
                    status, created_at, updated_at
             FROM license_plans ORDER BY product_id, name",
        )
        .all()
        .await?
        .results::<LicensePlanRow>()?
    } else {
        db.prepare(
            "SELECT id, product_id, name, license_model, default_activation_limit,
                    default_user_limit, default_duration_days, grace_days, configuration_json,
                    status, created_at, updated_at
             FROM license_plans WHERE product_id = ?1 ORDER BY name",
        )
        .bind(&[product_id.into()])?
        .all()
        .await?
        .results::<LicensePlanRow>()?
    };
    #[derive(Serialize)]
    struct List {
        items: Vec<LicensePlanRow>,
    }
    Response::from_json(&List { items: rows })
}

pub async fn create_plan(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreatePlanBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    if body.product_id.trim().is_empty() || body.name.trim().is_empty() {
        return err(
            400,
            "VALIDATION_FAILED",
            "product_id and name are required.",
        );
    }
    if !LICENSE_MODELS.contains(&body.license_model.as_str()) {
        return err(400, "VALIDATION_FAILED", "Unsupported license_model.");
    }
    let id = new_id();
    let now = now_iso();
    let act = body.default_activation_limit.unwrap_or(-1) as f64;
    let users = body.default_user_limit.unwrap_or(-1) as f64;
    let days = body.default_duration_days.unwrap_or(-1) as f64;
    let grace = body.grace_days.unwrap_or(-1) as f64;
    let cfg = plan_config_json(&body);
    let inserted = db
        .prepare(
            "INSERT INTO license_plans
             (id, product_id, name, license_model, default_activation_limit, default_user_limit,
              default_duration_days, grace_days, configuration_json, status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, NULLIF(?5, -1), NULLIF(?6, -1), NULLIF(?7, -1), NULLIF(?8, -1), ?9, 'active', ?10, ?10)",
        )
        .bind(&[
            id.clone().into(),
            body.product_id.clone().into(),
            body.name.trim().into(),
            body.license_model.clone().into(),
            act.into(),
            users.into(),
            days.into(),
            grace.into(),
            cfg.clone().into(),
            now.clone().into(),
        ])?
        .run()
        .await;
    if inserted.is_err() {
        return err(
            409,
            "CONFLICT",
            "Failed to create plan (duplicate name or missing product).",
        );
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "license_plan.create",
        "license_plan",
        &id,
    )
    .await;
    Ok(Response::from_json(&LicensePlanRow {
        id,
        product_id: body.product_id,
        name: body.name.trim().into(),
        license_model: body.license_model,
        default_activation_limit: body.default_activation_limit,
        default_user_limit: body.default_user_limit,
        default_duration_days: body.default_duration_days,
        grace_days: body.grace_days,
        configuration_json: Some(cfg),
        status: "active".into(),
        created_at: now.clone(),
        updated_at: now,
    })?
    .with_status(201))
}

fn plan_config_json(body: &CreatePlanBody) -> String {
    if let Some(raw) = body.configuration_json.as_deref().filter(|s| !s.is_empty()) {
        return raw.to_string();
    }
    let mut obj = serde_json::Map::new();
    if let Some(d) = body.updates_days {
        obj.insert("updates_days".into(), serde_json::json!(d));
    }
    if let Some(ch) = &body.allowed_channels {
        obj.insert("allowed_channels".into(), serde_json::json!(ch));
    }
    if let Some(f) = &body.features {
        obj.insert("features".into(), f.clone());
    }
    serde_json::Value::Object(obj).to_string()
}

#[derive(Deserialize)]
struct UpdatePlanBody {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    default_activation_limit: Option<i64>,
    #[serde(default)]
    default_user_limit: Option<i64>,
    #[serde(default)]
    default_duration_days: Option<i64>,
    #[serde(default)]
    grace_days: Option<i64>,
    #[serde(default)]
    configuration_json: Option<String>,
    #[serde(default)]
    updates_days: Option<i64>,
    #[serde(default)]
    allowed_channels: Option<Vec<String>>,
    #[serde(default)]
    features: Option<serde_json::Value>,
}

pub async fn update_plan(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: UpdatePlanBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    let now = now_iso();
    let mut cfg = body.configuration_json.clone().filter(|s| !s.is_empty());
    if cfg.is_none() {
        let create_like = CreatePlanBody {
            product_id: String::new(),
            name: String::new(),
            license_model: String::new(),
            default_activation_limit: None,
            default_user_limit: None,
            default_duration_days: None,
            grace_days: None,
            configuration_json: None,
            updates_days: body.updates_days,
            allowed_channels: body.allowed_channels.clone(),
            features: body.features.clone(),
        };
        let built = plan_config_json(&create_like);
        if built != "{}" {
            cfg = Some(built);
        }
    }
    let status = body.status.clone().unwrap_or_default();
    if !status.is_empty() && !matches!(status.as_str(), "active" | "archived" | "inactive") {
        return err(
            400,
            "VALIDATION_FAILED",
            "status must be active or archived.",
        );
    }
    db.prepare(
        "UPDATE license_plans SET
            name = COALESCE(NULLIF(?1, ''), name),
            status = COALESCE(NULLIF(?2, ''), status),
            default_activation_limit = CASE WHEN ?3 < 0 THEN default_activation_limit ELSE ?3 END,
            default_user_limit = CASE WHEN ?4 < 0 THEN default_user_limit ELSE ?4 END,
            default_duration_days = CASE WHEN ?5 < 0 THEN default_duration_days ELSE ?5 END,
            grace_days = CASE WHEN ?6 < 0 THEN grace_days ELSE ?6 END,
            configuration_json = COALESCE(NULLIF(?7, ''), configuration_json),
            updated_at = ?8
         WHERE id = ?9",
    )
    .bind(&[
        body.name.clone().unwrap_or_default().into(),
        status.into(),
        body.default_activation_limit
            .map(|v| v as f64)
            .unwrap_or(-1.0)
            .into(),
        body.default_user_limit
            .map(|v| v as f64)
            .unwrap_or(-1.0)
            .into(),
        body.default_duration_days
            .map(|v| v as f64)
            .unwrap_or(-1.0)
            .into(),
        body.grace_days.map(|v| v as f64).unwrap_or(-1.0).into(),
        cfg.unwrap_or_default().into(),
        now.into(),
        id.clone().into(),
    ])?
    .run()
    .await?;
    let _ = audit(
        &db,
        &session.admin_user_id,
        "license_plan.update",
        "license_plan",
        &id,
    )
    .await;
    let row = db
        .prepare(
            "SELECT id, product_id, name, license_model, default_activation_limit,
                    default_user_limit, default_duration_days, grace_days, configuration_json,
                    status, created_at, updated_at
             FROM license_plans WHERE id = ?1",
        )
        .bind(&[id.into()])?
        .first::<LicensePlanRow>(None)
        .await?;
    match row {
        Some(r) => Response::from_json(&r),
        None => err(404, "NOT_FOUND", "Plan not found."),
    }
}

#[derive(Deserialize)]
struct ChannelStatusBody {
    status: String,
}

pub async fn set_channel_status(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "releases.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: ChannelStatusBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    let status = body.status.trim().to_lowercase();
    if !matches!(status.as_str(), "active" | "inactive" | "archived") {
        return err(
            400,
            "VALIDATION_FAILED",
            "status must be active, inactive, or archived.",
        );
    }
    db.prepare("UPDATE release_channels SET status = ?1 WHERE id = ?2")
        .bind(&[status.clone().into(), id.clone().into()])?
        .run()
        .await?;
    let _ = audit(
        &db,
        &session.admin_user_id,
        "release_channel.status",
        "release_channel",
        &id,
    )
    .await;
    Response::from_json(&serde_json::json!({ "id": id, "status": status }))
}

// ——— Product platforms ———

#[derive(Deserialize, Serialize)]
pub struct PlatformRow {
    pub id: String,
    pub product_id: String,
    pub os: String,
    pub architecture: String,
    pub installer_type: Option<String>,
    pub is_supported: i64,
    pub created_at: String,
}

#[derive(Deserialize)]
struct CreatePlatformBody {
    product_id: String,
    os: String,
    architecture: String,
    installer_type: Option<String>,
}

pub async fn list_platforms(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let product_id = url
        .query_pairs()
        .find(|(k, _)| k == "product_id")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    let rows = if product_id.is_empty() {
        db.prepare(
            "SELECT id, product_id, os, architecture, installer_type, is_supported, created_at
             FROM product_platforms ORDER BY product_id, os, architecture",
        )
        .all()
        .await?
        .results::<PlatformRow>()?
    } else {
        db.prepare(
            "SELECT id, product_id, os, architecture, installer_type, is_supported, created_at
             FROM product_platforms WHERE product_id = ?1 ORDER BY os, architecture",
        )
        .bind(&[product_id.into()])?
        .all()
        .await?
        .results::<PlatformRow>()?
    };
    #[derive(Serialize)]
    struct List {
        items: Vec<PlatformRow>,
    }
    Response::from_json(&List { items: rows })
}

pub async fn create_platform(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "products.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreatePlatformBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    if body.product_id.trim().is_empty()
        || body.os.trim().is_empty()
        || body.architecture.trim().is_empty()
    {
        return err(
            400,
            "VALIDATION_FAILED",
            "product_id, os, and architecture are required.",
        );
    }
    let id = new_id();
    let now = now_iso();
    let installer = body
        .installer_type
        .as_ref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let inserted = db
        .prepare(
            "INSERT INTO product_platforms
             (id, product_id, os, architecture, installer_type, is_supported, created_at)
             VALUES (?1, ?2, ?3, ?4, NULLIF(?5, ''), 1, ?6)",
        )
        .bind(&[
            id.clone().into(),
            body.product_id.clone().into(),
            body.os.trim().to_lowercase().into(),
            body.architecture.trim().to_lowercase().into(),
            installer.clone().unwrap_or_default().into(),
            now.clone().into(),
        ])?
        .run()
        .await;
    if inserted.is_err() {
        return err(
            409,
            "CONFLICT",
            "Failed to create platform (duplicate os/arch or missing product).",
        );
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "product_platform.create",
        "product_platform",
        &id,
    )
    .await;
    Ok(Response::from_json(&PlatformRow {
        id,
        product_id: body.product_id,
        os: body.os.trim().to_lowercase(),
        architecture: body.architecture.trim().to_lowercase(),
        installer_type: installer,
        is_supported: 1,
        created_at: now,
    })?
    .with_status(201))
}

// ——— Release channels ———

#[derive(Deserialize)]
struct CreateChannelBody {
    product_id: String,
    channel_code: String,
    name: String,
}

#[derive(Serialize)]
struct ChannelRow {
    id: String,
    product_id: String,
    channel_code: String,
    name: String,
    status: String,
    created_at: String,
}

pub async fn create_channel(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "releases.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreateChannelBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    if body.product_id.trim().is_empty()
        || body.channel_code.trim().is_empty()
        || body.name.trim().is_empty()
    {
        return err(
            400,
            "VALIDATION_FAILED",
            "product_id, channel_code, and name are required.",
        );
    }
    let id = new_id();
    let now = now_iso();
    let code = body.channel_code.trim().to_lowercase();
    let inserted = db
        .prepare(
            "INSERT INTO release_channels (id, product_id, channel_code, name, status, created_at)
             VALUES (?1, ?2, ?3, ?4, 'active', ?5)",
        )
        .bind(&[
            id.clone().into(),
            body.product_id.clone().into(),
            code.clone().into(),
            body.name.trim().into(),
            now.clone().into(),
        ])?
        .run()
        .await;
    if inserted.is_err() {
        return err(
            409,
            "CONFLICT",
            "Failed to create channel (duplicate code or missing product).",
        );
    }

    let _ = audit(
        &db,
        &session.admin_user_id,
        "release_channel.create",
        "release_channel",
        &id,
    )
    .await;
    Ok(Response::from_json(&ChannelRow {
        id,
        product_id: body.product_id,
        channel_code: code,
        name: body.name.trim().into(),
        status: "active".into(),
        created_at: now,
    })?
    .with_status(201))
}

// ——— Administrators ———

#[derive(Serialize)]
struct AdminUserRow {
    id: String,
    email: String,
    status: String,
    mfa_enabled: bool,
    roles: Vec<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
struct CreateAdminBody {
    email: String,
    role_code: String,
    /// Optional; generated if omitted. Returned once in the response.
    temporary_password: Option<String>,
}

#[derive(Deserialize)]
struct SetAdminStatusBody {
    status: String,
}

#[derive(Deserialize)]
struct SetAdminRoleBody {
    role_code: String,
}

pub async fn list_admins(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "admins.write").await {
        return Ok(res);
    }
    #[derive(Deserialize)]
    struct Row {
        id: String,
        email: String,
        status: String,
        mfa_enabled: i64,
        created_at: String,
        updated_at: String,
    }
    let users = db
        .prepare(
            "SELECT id, email, status, mfa_enabled, created_at, updated_at
             FROM admin_users ORDER BY email",
        )
        .all()
        .await?
        .results::<Row>()?;

    let mut items = Vec::new();
    for u in users {
        #[derive(Deserialize)]
        struct RoleRow {
            role_code: String,
        }
        let roles = db
            .prepare(
                "SELECT r.role_code FROM admin_roles r
                 JOIN admin_user_roles ur ON ur.admin_role_id = r.id
                 WHERE ur.admin_user_id = ?1",
            )
            .bind(&[u.id.clone().into()])?
            .all()
            .await?
            .results::<RoleRow>()?
            .into_iter()
            .map(|r| r.role_code)
            .collect();
        items.push(AdminUserRow {
            id: u.id,
            email: u.email,
            status: u.status,
            mfa_enabled: u.mfa_enabled != 0,
            roles,
            created_at: u.created_at,
            updated_at: u.updated_at,
        });
    }
    #[derive(Serialize)]
    struct List {
        items: Vec<AdminUserRow>,
    }
    Response::from_json(&List { items })
}

pub async fn list_roles(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "admins.write").await {
        return Ok(res);
    }
    #[derive(Deserialize, Serialize)]
    struct Role {
        id: String,
        role_code: String,
        name: String,
        description: Option<String>,
    }
    let items = db
        .prepare("SELECT id, role_code, name, description FROM admin_roles ORDER BY role_code")
        .all()
        .await?
        .results::<Role>()?;
    #[derive(Serialize)]
    struct List {
        items: Vec<Role>,
    }
    Response::from_json(&List { items })
}

pub async fn create_admin(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "admins.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let body: CreateAdminBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    let email = body.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return err(400, "VALIDATION_FAILED", "Valid email is required.");
    }
    let temp = body
        .temporary_password
        .filter(|p| !p.trim().is_empty())
        .unwrap_or_else(|| {
            let hex = new_session_token().unwrap_or_else(|_| "abcdef0123456789abcdef01".into());
            format!("Tmp-{hex}-Aa1!")
        });
    if validate_password_strength(&temp).is_err() {
        return err(400, "VALIDATION_FAILED", "temporary_password fails policy.");
    }

    #[derive(Deserialize)]
    struct RoleId {
        id: String,
    }
    let Some(role) = db
        .prepare("SELECT id FROM admin_roles WHERE role_code = ?1")
        .bind(&[body.role_code.clone().into()])?
        .first::<RoleId>(None)
        .await?
    else {
        return err(400, "VALIDATION_FAILED", "Unknown role_code.");
    };

    let id = new_id();
    let now = now_iso();
    let hash = hash_password(&temp).map_err(|e| Error::RustError(e.to_string()))?;
    let inserted = db
        .prepare(
            "INSERT INTO admin_users (id, email, password_hash, status, mfa_enabled, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'active', 0, ?4, ?5)",
        )
        .bind(&[
            id.clone().into(),
            email.clone().into(),
            hash.into(),
            now.clone().into(),
            now.clone().into(),
        ])?
        .run()
        .await;
    if inserted.is_err() {
        return err(
            409,
            "CONFLICT",
            "Failed to create admin (duplicate email?).",
        );
    }

    db.prepare(
        "INSERT INTO admin_user_roles (admin_user_id, admin_role_id, assigned_at)
         VALUES (?1, ?2, ?3)",
    )
    .bind(&[id.clone().into(), role.id.into(), now.clone().into()])?
    .run()
    .await?;

    let _ = audit(
        &db,
        &session.admin_user_id,
        "admin.create",
        "admin_user",
        &id,
    )
    .await;

    #[derive(Serialize)]
    struct Created {
        id: String,
        email: String,
        status: String,
        roles: Vec<String>,
        temporary_password: String,
        note: &'static str,
    }
    Ok(Response::from_json(&Created {
        id,
        email,
        status: "active".into(),
        roles: vec![body.role_code],
        temporary_password: temp,
        note: "Copy the temporary password now; it is not stored in plaintext and will not be shown again.",
    })?
    .with_status(201))
}

pub async fn set_admin_status(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "admins.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    if id.is_empty() {
        return err(400, "VALIDATION_FAILED", "Admin id required.");
    }
    if id == session.admin_user_id {
        return err(400, "VALIDATION_FAILED", "Cannot change your own status.");
    }
    let body: SetAdminStatusBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    if !matches!(body.status.as_str(), "active" | "disabled" | "locked") {
        return err(
            400,
            "VALIDATION_FAILED",
            "status must be active|disabled|locked.",
        );
    }
    db.prepare("UPDATE admin_users SET status = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[
            body.status.clone().into(),
            now_iso().into(),
            id.clone().into(),
        ])?
        .run()
        .await?;
    if body.status != "active" {
        db.prepare("UPDATE admin_sessions SET revoked_at = ?1 WHERE admin_user_id = ?2 AND revoked_at IS NULL")
            .bind(&[now_iso().into(), id.clone().into()])?
            .run()
            .await?;
    }
    let _ = audit(
        &db,
        &session.admin_user_id,
        "admin.status_change",
        "admin_user",
        &id,
    )
    .await;
    #[derive(Serialize)]
    struct OkBody {
        id: String,
        status: String,
    }
    Response::from_json(&OkBody {
        id,
        status: body.status,
    })
}

pub async fn set_admin_role(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "admins.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    if id.is_empty() {
        return err(400, "VALIDATION_FAILED", "Admin id required.");
    }
    let body: SetAdminRoleBody = match req.json().await {
        Ok(b) => b,
        Err(_) => return err(400, "VALIDATION_FAILED", "Invalid JSON body."),
    };
    #[derive(Deserialize)]
    struct RoleId {
        id: String,
    }
    let Some(role) = db
        .prepare("SELECT id FROM admin_roles WHERE role_code = ?1")
        .bind(&[body.role_code.clone().into()])?
        .first::<RoleId>(None)
        .await?
    else {
        return err(400, "VALIDATION_FAILED", "Unknown role_code.");
    };
    let now = now_iso();
    db.prepare("DELETE FROM admin_user_roles WHERE admin_user_id = ?1")
        .bind(&[id.clone().into()])?
        .run()
        .await?;
    db.prepare(
        "INSERT INTO admin_user_roles (admin_user_id, admin_role_id, assigned_at)
         VALUES (?1, ?2, ?3)",
    )
    .bind(&[id.clone().into(), role.id.into(), now.into()])?
    .run()
    .await?;
    let _ = audit(
        &db,
        &session.admin_user_id,
        "admin.role_change",
        "admin_user",
        &id,
    )
    .await;
    #[derive(Serialize)]
    struct OkBody {
        id: String,
        role_code: String,
    }
    Response::from_json(&OkBody {
        id,
        role_code: body.role_code,
    })
}
