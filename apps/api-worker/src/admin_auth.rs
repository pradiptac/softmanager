//! Admin authentication HTTP handlers (Phase 4).
//! Authorization is enforced server-side; cookies are HttpOnly.

use api_contracts::{
    AdminLoginRequest, AdminLoginResponse, AdminMfaConfirmRequest, AdminMfaSetupResponse,
    AdminMfaVerifyRequest, ApiErrorBody, ApiErrorDetail,
};
use auth_core::{
    generate_totp_secret, has_permission, hash_session_token, new_session_token, verify_password,
    verify_totp,
};
use serde::{Deserialize, Serialize};
use worker::*;

const SESSION_COOKIE: &str = "softmanager_session";
const SESSION_TTL_SECS: i64 = 60 * 60 * 12;
const LOGIN_WINDOW_SECS: i64 = 15 * 60;
const LOGIN_MAX_FAILURES: i64 = 10;

#[derive(Deserialize)]
struct AdminRow {
    id: String,
    #[allow(dead_code)]
    email: String,
    password_hash: String,
    status: String,
    mfa_enabled: i64,
    mfa_secret: Option<String>,
}

#[derive(Deserialize)]
pub struct SessionRow {
    pub id: String,
    pub admin_user_id: String,
    expires_at: String,
    revoked_at: Option<String>,
}

#[derive(Serialize)]
struct OkMessage {
    status: &'static str,
}

fn now_ms() -> i64 {
    Date::now().as_millis() as i64
}

fn format_iso(ms: i64) -> String {
    format!("{ms}")
}

fn now_iso() -> String {
    format_iso(now_ms())
}

fn error_response(status: u16, code: &str, message: &str, retryable: bool) -> Result<Response> {
    let res = Response::from_json(&ApiErrorBody {
        error: ApiErrorDetail {
            code: code.into(),
            message: message.into(),
            request_id: Some(new_session_token().unwrap_or_else(|_| "req".into())),
            retryable,
        },
    })?;
    Ok(res.with_status(status))
}

async fn record_login_attempt(db: &D1Database, email: &str, success: bool) -> Result<()> {
    db.prepare(
        "INSERT INTO login_attempts (id, email, success, created_at) VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "attempt".into())
            .into(),
        email.into(),
        if success { 1.0f64 } else { 0.0f64 }.into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

async fn too_many_failures(db: &D1Database, email: &str) -> Result<bool> {
    let cutoff = format_iso(now_ms() - LOGIN_WINDOW_SECS * 1000);
    #[derive(Deserialize)]
    struct CountRow {
        c: i64,
    }
    let row = db
        .prepare(
            "SELECT COUNT(*) as c FROM login_attempts
             WHERE email = ?1 AND success = 0 AND created_at >= ?2",
        )
        .bind(&[email.into(), cutoff.into()])?
        .first::<CountRow>(None)
        .await?;
    Ok(row.map(|r| r.c >= LOGIN_MAX_FAILURES).unwrap_or(false))
}

pub async fn login(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminLoginRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Request body must include email and password.",
                false,
            );
        }
    };
    let email = body.email.trim().to_ascii_lowercase();
    if email.is_empty() || body.password.is_empty() {
        return error_response(
            400,
            "VALIDATION_FAILED",
            "Request body must include email and password.",
            false,
        );
    }

    if too_many_failures(&db, &email).await? {
        return error_response(429, "RATE_LIMITED", "Too many login attempts.", true);
    }

    let user = db
        .prepare(
            "SELECT id, email, password_hash, status, mfa_enabled, mfa_secret
             FROM admin_users WHERE email = ?1",
        )
        .bind(&[email.clone().into()])?
        .first::<AdminRow>(None)
        .await?;

    let Some(user) = user else {
        let _ = record_login_attempt(&db, &email, false).await;
        return error_response(401, "UNAUTHORIZED", "Invalid credentials.", false);
    };

    if user.status != "active"
        || !verify_password(&body.password, &user.password_hash).unwrap_or(false)
    {
        let _ = record_login_attempt(&db, &email, false).await;
        return error_response(401, "UNAUTHORIZED", "Invalid credentials.", false);
    }

    let _ = record_login_attempt(&db, &email, true).await;

    if user.mfa_enabled != 0 {
        let challenge = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
        let challenge_hash = hash_session_token(&challenge);
        let now = now_ms();
        let exp = now + 300_000;
        let _ = db
            .prepare(
                "INSERT INTO mfa_challenges (id, admin_user_id, token_hash, expires_at, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .bind(&[
                new_session_token().unwrap_or_else(|_| "mfa".into()).into(),
                user.id.clone().into(),
                challenge_hash.into(),
                format_iso(exp).into(),
                format_iso(now).into(),
            ])?
            .run()
            .await;
        let mut res = Response::from_json(&AdminLoginResponse {
            admin_user_id: user.id,
            mfa_required: true,
            mfa_setup_required: false,
            session_expires_at: None,
        })?;
        res.headers_mut().set(
            "Set-Cookie",
            &format!(
                "{SESSION_COOKIE}={challenge}; HttpOnly; Secure; Path=/; SameSite=Strict; Max-Age=300"
            ),
        )?;
        return Ok(res);
    }

    let mut setup_required = false;
    if require_admin_mfa(&ctx.env) {
        let roles = load_roles(&db, &user.id).await?;
        if roles.iter().any(|r| {
            matches!(
                r.as_str(),
                "super_admin" | "license_admin" | "release_manager"
            )
        }) {
            // Issue a session so the admin can call mfa/setup + mfa/confirm; other
            // privileged APIs stay blocked until MFA is enrolled.
            setup_required = true;
        }
    }

    issue_session(&db, &user.id, setup_required).await
}

fn require_admin_mfa(env: &Env) -> bool {
    env.var("REQUIRE_ADMIN_MFA")
        .ok()
        .map(|v| v.to_string() == "1")
        .or_else(|| {
            env.secret("REQUIRE_ADMIN_MFA")
                .ok()
                .map(|v| v.to_string() == "1")
        })
        .unwrap_or(false)
}

async fn issue_session(
    db: &D1Database,
    admin_user_id: &str,
    mfa_setup_required: bool,
) -> Result<Response> {
    let token = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
    let token_hash = hash_session_token(&token);
    let now = now_ms();
    let expires_ms = now + SESSION_TTL_SECS * 1000;
    let session_id = new_session_token().unwrap_or_else(|_| "session".into());

    db.prepare(
        "INSERT INTO admin_sessions (id, admin_user_id, session_token_hash, created_at, expires_at, last_seen_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?4)",
    )
    .bind(&[
        session_id.into(),
        admin_user_id.into(),
        token_hash.into(),
        format_iso(now).into(),
        format_iso(expires_ms).into(),
    ])?
    .run()
    .await?;

    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
         VALUES (?1, ?2, 'admin.login', 'admin_user', ?2, ?3)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.into(),
        format_iso(now).into(),
    ])?
    .run()
    .await?;

    let mut res = Response::from_json(&AdminLoginResponse {
        admin_user_id: admin_user_id.into(),
        mfa_required: false,
        mfa_setup_required,
        session_expires_at: Some(format_iso(expires_ms)),
    })?;
    res.headers_mut().set(
        "Set-Cookie",
        &format!(
            "{SESSION_COOKIE}={token}; HttpOnly; Secure; Path=/; SameSite=Strict; Max-Age={SESSION_TTL_SECS}"
        ),
    )?;
    Ok(res)
}

/// Begin TOTP enrollment for the authenticated admin (stores secret, leaves mfa_enabled=0).
pub async fn mfa_setup(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let Some(session) = load_session(&db, &req).await? else {
        return error_response(401, "UNAUTHORIZED", "Not authenticated.", false);
    };
    let user = db
        .prepare(
            "SELECT id, email, password_hash, status, mfa_enabled, mfa_secret
             FROM admin_users WHERE id = ?1",
        )
        .bind(&[session.admin_user_id.clone().into()])?
        .first::<AdminRow>(None)
        .await?
        .ok_or_else(|| Error::RustError("user missing".into()))?;
    if user.mfa_enabled != 0 {
        return error_response(400, "VALIDATION_FAILED", "MFA is already enabled.", false);
    }
    let secret = generate_totp_secret();
    db.prepare("UPDATE admin_users SET mfa_secret = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[
            secret.clone().into(),
            now_iso().into(),
            user.id.clone().into(),
        ])?
        .run()
        .await?;
    let email_enc = urlencoding_minimal(&user.email);
    let otpauth_url = format!(
        "otpauth://totp/Softmanager:{email_enc}?secret={secret}&issuer=Softmanager&digits=6&period=30"
    );
    Response::from_json(&AdminMfaSetupResponse {
        secret,
        otpauth_url,
    })
}

/// Confirm TOTP and enable MFA; rotates to a fresh full session.
pub async fn mfa_confirm(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminMfaConfirmRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Request body must include code.",
                false,
            );
        }
    };
    let Some(session) = load_session(&db, &req).await? else {
        return error_response(401, "UNAUTHORIZED", "Not authenticated.", false);
    };
    let user = db
        .prepare(
            "SELECT id, email, password_hash, status, mfa_enabled, mfa_secret
             FROM admin_users WHERE id = ?1",
        )
        .bind(&[session.admin_user_id.clone().into()])?
        .first::<AdminRow>(None)
        .await?
        .ok_or_else(|| Error::RustError("user missing".into()))?;
    if user.mfa_enabled != 0 {
        return error_response(400, "VALIDATION_FAILED", "MFA is already enabled.", false);
    }
    let secret = match user.mfa_secret.as_deref() {
        Some(s) if !s.is_empty() => s,
        _ => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Call mfa/setup before confirming.",
                false,
            );
        }
    };
    let now_secs = Date::now().as_millis() / 1000;
    if !verify_totp(secret, body.code.trim(), now_secs).unwrap_or(false) {
        return error_response(401, "UNAUTHORIZED", "Invalid MFA code.", false);
    }
    db.prepare("UPDATE admin_users SET mfa_enabled = 1, updated_at = ?1 WHERE id = ?2")
        .bind(&[now_iso().into(), user.id.clone().into()])?
        .run()
        .await?;
    // Revoke the bootstrap session; issue a normal one.
    let _ = db
        .prepare("UPDATE admin_sessions SET revoked_at = ?1 WHERE id = ?2")
        .bind(&[now_iso().into(), session.id.into()])?
        .run()
        .await;
    issue_session(&db, &user.id, false).await
}

fn urlencoding_minimal(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub async fn mfa_verify(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminMfaVerifyRequest = req.json().await?;
    let cookie = req.headers().get("Cookie")?.unwrap_or_default();
    let pending = cookie
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix(&format!("{SESSION_COOKIE}=")))
        .unwrap_or("");
    // Reject empty and legacy predictable mfa:{user_id} cookies.
    if pending.is_empty() || pending.starts_with("mfa:") {
        return error_response(401, "UNAUTHORIZED", "MFA session missing.", false);
    }

    let token_hash = hash_session_token(pending);
    #[derive(Deserialize)]
    struct Challenge {
        admin_user_id: String,
        expires_at: String,
    }
    let challenge = db
        .prepare("SELECT admin_user_id, expires_at FROM mfa_challenges WHERE token_hash = ?1")
        .bind(&[token_hash.clone().into()])?
        .first::<Challenge>(None)
        .await?;
    let Some(challenge) = challenge else {
        return error_response(401, "UNAUTHORIZED", "MFA session missing.", false);
    };
    let exp = challenge.expires_at.parse::<i64>().unwrap_or(0);
    if exp < now_ms() {
        let _ = db
            .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
            .bind(&[token_hash.clone().into()])?
            .run()
            .await;
        return error_response(401, "UNAUTHORIZED", "MFA session expired.", false);
    }

    let user = db
        .prepare(
            "SELECT id, email, password_hash, status, mfa_enabled, mfa_secret
             FROM admin_users WHERE id = ?1",
        )
        .bind(&[challenge.admin_user_id.into()])?
        .first::<AdminRow>(None)
        .await?
        .ok_or_else(|| Error::RustError("user missing".into()))?;

    if user.mfa_enabled == 0 {
        return error_response(400, "VALIDATION_FAILED", "MFA is not enabled.", false);
    }
    let secret = match user.mfa_secret.as_deref() {
        Some(s) => s,
        None => return error_response(400, "VALIDATION_FAILED", "MFA is not configured.", false),
    };
    let now_secs = Date::now().as_millis() / 1000;
    if !verify_totp(secret, body.code.trim(), now_secs).unwrap_or(false) {
        return error_response(401, "UNAUTHORIZED", "Invalid MFA code.", false);
    }
    let _ = db
        .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
        .bind(&[token_hash.into()])?
        .run()
        .await;
    issue_session(&db, &user.id, false).await
}

pub async fn logout(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Some(session) = load_session(&db, &req).await? {
        db.prepare("UPDATE admin_sessions SET revoked_at = ?1 WHERE id = ?2")
            .bind(&[now_iso().into(), session.id.into()])?
            .run()
            .await?;
    }
    let mut res = Response::from_json(&OkMessage {
        status: "logged_out",
    })?;
    res.headers_mut().set(
        "Set-Cookie",
        &format!("{SESSION_COOKIE}=; HttpOnly; Secure; Path=/; SameSite=Strict; Max-Age=0"),
    )?;
    Ok(res)
}

pub async fn me(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let Some(session) = load_session(&db, &req).await? else {
        return error_response(401, "UNAUTHORIZED", "Not authenticated.", false);
    };

    let roles = load_roles(&db, &session.admin_user_id).await?;
    let mfa_enabled = db
        .prepare("SELECT mfa_enabled FROM admin_users WHERE id = ?1")
        .bind(&[session.admin_user_id.clone().into()])?
        .first::<MfaFlag>(None)
        .await?
        .map(|r| r.mfa_enabled != 0)
        .unwrap_or(false);
    #[derive(Serialize)]
    struct MeResponse {
        admin_user_id: String,
        roles: Vec<String>,
        can_write_licenses: bool,
        mfa_enabled: bool,
    }
    Response::from_json(&MeResponse {
        can_write_licenses: has_permission(&roles, "licenses.write"),
        admin_user_id: session.admin_user_id,
        roles,
        mfa_enabled,
    })
}

#[derive(Deserialize)]
struct MfaFlag {
    mfa_enabled: i64,
}

async fn load_session(db: &D1Database, req: &Request) -> Result<Option<SessionRow>> {
    let cookie = req.headers().get("Cookie")?.unwrap_or_default();
    let token = cookie
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix(&format!("{SESSION_COOKIE}=")))
        .map(str::to_string);
    let Some(token) = token else {
        return Ok(None);
    };
    if token.starts_with("mfa:") {
        return Ok(None);
    }
    let token_hash = hash_session_token(&token);
    let now = now_iso();
    let session = db
        .prepare(
            "SELECT id, admin_user_id, expires_at, revoked_at FROM admin_sessions
             WHERE session_token_hash = ?1",
        )
        .bind(&[token_hash.into()])?
        .first::<SessionRow>(None)
        .await?;
    let Some(session) = session else {
        return Ok(None);
    };
    if session.revoked_at.is_some() || session.expires_at < now {
        return Ok(None);
    }
    let _ = db
        .prepare("UPDATE admin_sessions SET last_seen_at = ?1 WHERE id = ?2")
        .bind(&[now.into(), session.id.clone().into()])?
        .run()
        .await;
    Ok(Some(session))
}

async fn load_roles(db: &D1Database, admin_user_id: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct RoleRow {
        role_code: String,
    }
    let rows = db
        .prepare(
            "SELECT r.role_code AS role_code
             FROM admin_user_roles ur
             JOIN admin_roles r ON r.id = ur.admin_role_id
             WHERE ur.admin_user_id = ?1",
        )
        .bind(&[admin_user_id.into()])?
        .all()
        .await?
        .results::<RoleRow>()?;
    Ok(rows.into_iter().map(|r| r.role_code).collect())
}

/// Require an authenticated admin with `permission`.
#[allow(dead_code)] // used by later admin CRUD handlers
pub async fn require_permission(
    db: &D1Database,
    req: &Request,
    env: &Env,
    permission: &str,
) -> std::result::Result<SessionRow, Response> {
    let session = match load_session(db, req).await {
        Ok(Some(s)) => s,
        Ok(None) => {
            return Err(error_response(401, "UNAUTHORIZED", "Not authenticated.", false).unwrap())
        }
        Err(_) => {
            return Err(error_response(500, "INTERNAL", "Session lookup failed.", true).unwrap())
        }
    };
    let roles = load_roles(db, &session.admin_user_id)
        .await
        .unwrap_or_default();
    if require_admin_mfa(env)
        && roles.iter().any(|r| {
            matches!(
                r.as_str(),
                "super_admin" | "license_admin" | "release_manager"
            )
        })
    {
        if let Ok(stmt) = db
            .prepare("SELECT mfa_enabled FROM admin_users WHERE id = ?1")
            .bind(&[session.admin_user_id.clone().into()])
        {
            if let Ok(Some(row)) = stmt.first::<MfaFlag>(None).await {
                if row.mfa_enabled == 0 {
                    return Err(error_response(
                        403,
                        "MFA_SETUP_REQUIRED",
                        "Enroll MFA via /api/v1/admin/auth/mfa/setup before using admin APIs.",
                        false,
                    )
                    .unwrap());
                }
            }
        }
    }
    if !has_permission(&roles, permission) {
        return Err(error_response(403, "FORBIDDEN", "Missing permission.", false).unwrap());
    }
    Ok(session)
}
