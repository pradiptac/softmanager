//! Admin authentication HTTP handlers (Phase 4).
//! Authorization is enforced server-side; cookies are HttpOnly.

use api_contracts::{
    AdminChangePasswordRequest, AdminForgotPasswordRequest, AdminForgotPasswordResponse,
    AdminLoginRequest, AdminLoginResponse, AdminMfaConfirmRequest, AdminMfaSetupResponse,
    AdminMfaVerifyRequest, AdminResetPasswordRequest, ApiErrorBody, ApiErrorDetail,
};
use auth_core::{
    generate_totp_secret, has_permission, hash_password, hash_session_token, new_session_token,
    validate_password_strength, verify_password, verify_totp,
};
use serde::{Deserialize, Serialize};
use worker::*;

const SESSION_COOKIE: &str = "softmanager_session";
const SESSION_TTL_SECS: i64 = 60 * 60 * 12;
const LOGIN_WINDOW_SECS: i64 = 15 * 60;
const LOGIN_MAX_FAILURES: i64 = 10;
const MFA_MAX_FAILURES: i64 = 8;
const RESET_TOKEN_TTL_SECS: i64 = 60 * 60;
const FORGOT_WINDOW_SECS: i64 = 60 * 60;
const FORGOT_MAX_PER_WINDOW: i64 = 5;

#[derive(Deserialize)]
struct AdminRow {
    id: String,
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
    crate::timefmt::now_ms()
}

fn now_iso() -> String {
    crate::timefmt::now_iso()
}

fn format_iso(ms: i64) -> String {
    crate::timefmt::ms_to_iso(ms)
}

fn parse_ms(raw: &str) -> Option<i64> {
    crate::timefmt::parse_ms(raw)
}

/// Cross-origin admin SPA (e.g. `*.pages.dev` → `api*.iotware.store`) needs
/// `SameSite=None; Secure` or the browser will withhold `softmanager_session`.
fn set_session_cookie(res: &mut Response, value: &str, max_age_secs: i64) -> Result<()> {
    res.headers_mut().set(
        "Set-Cookie",
        &format!(
            "{SESSION_COOKIE}={value}; HttpOnly; Secure; Path=/; SameSite=None; Max-Age={max_age_secs}"
        ),
    )?;
    Ok(())
}

fn clear_session_cookie(res: &mut Response) -> Result<()> {
    set_session_cookie(res, "", 0)
}

fn cookie_value(req: &Request, name: &str) -> Result<String> {
    let cookie = req.headers().get("Cookie")?.unwrap_or_default();
    let prefix = format!("{name}=");
    Ok(cookie
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix(&prefix))
        .unwrap_or("")
        .to_string())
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

    if user.mfa_enabled != 0 {
        // Do not count password success until MFA completes (see mfa_verify).
        let challenge = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
        let challenge_hash = hash_session_token(&challenge);
        let now = now_ms();
        let exp = now + 300_000;
        db.prepare(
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
        .await?;
        let mut res = Response::from_json(&AdminLoginResponse {
            admin_user_id: user.id,
            mfa_required: true,
            mfa_setup_required: false,
            mfa_token: Some(challenge.clone()),
            session_expires_at: None,
        })?;
        set_session_cookie(&mut res, &challenge, 300)?;
        return Ok(res);
    }

    let _ = record_login_attempt(&db, &email, true).await;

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
        mfa_token: None,
        session_expires_at: Some(format_iso(expires_ms)),
    })?;
    set_session_cookie(&mut res, &token, SESSION_TTL_SECS)?;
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
    let body: AdminMfaVerifyRequest = match req.json().await {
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
    // Prefer body token (cross-origin SPA); fall back to cookie when present.
    let from_body = body
        .mfa_token
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("");
    let from_cookie = cookie_value(&req, SESSION_COOKIE)?;
    let pending = if !from_body.is_empty() {
        from_body
    } else {
        from_cookie.as_str()
    };
    // Reject empty and legacy predictable mfa:{user_id} cookies.
    if pending.is_empty() || pending.starts_with("mfa:") {
        return error_response(401, "UNAUTHORIZED", "MFA session missing.", false);
    }

    let token_hash = hash_session_token(pending);
    #[derive(Deserialize)]
    struct Challenge {
        admin_user_id: String,
        expires_at: String,
        #[serde(default)]
        failed_attempts: i64,
    }
    let challenge = db
        .prepare(
            "SELECT admin_user_id, expires_at, IFNULL(failed_attempts, 0) AS failed_attempts
             FROM mfa_challenges WHERE token_hash = ?1",
        )
        .bind(&[token_hash.clone().into()])?
        .first::<Challenge>(None)
        .await?;
    let Some(challenge) = challenge else {
        return error_response(401, "UNAUTHORIZED", "MFA session missing.", false);
    };
    let exp = parse_ms(&challenge.expires_at).unwrap_or(0);
    if exp < now_ms() {
        let _ = db
            .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
            .bind(&[token_hash.clone().into()])?
            .run()
            .await;
        return error_response(401, "UNAUTHORIZED", "MFA session expired.", false);
    }
    if challenge.failed_attempts >= MFA_MAX_FAILURES {
        let _ = db
            .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
            .bind(&[token_hash.clone().into()])?
            .run()
            .await;
        return error_response(
            429,
            "RATE_LIMITED",
            "Too many MFA attempts. Sign in again.",
            true,
        );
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
        let next = challenge.failed_attempts + 1;
        if next >= MFA_MAX_FAILURES {
            let _ = db
                .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
                .bind(&[token_hash.into()])?
                .run()
                .await;
            return error_response(
                429,
                "RATE_LIMITED",
                "Too many MFA attempts. Sign in again.",
                true,
            );
        }
        let _ = db
            .prepare("UPDATE mfa_challenges SET failed_attempts = ?1 WHERE token_hash = ?2")
            .bind(&[(next as f64).into(), token_hash.into()])?
            .run()
            .await;
        return error_response(401, "UNAUTHORIZED", "Invalid MFA code.", false);
    }
    let _ = db
        .prepare("DELETE FROM mfa_challenges WHERE token_hash = ?1")
        .bind(&[token_hash.into()])?
        .run()
        .await;
    let _ = record_login_attempt(&db, &user.email, true).await;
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
    clear_session_cookie(&mut res)?;
    Ok(res)
}

pub async fn me(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let Some(session) = load_session(&db, &req).await? else {
        return error_response(401, "UNAUTHORIZED", "Not authenticated.", false);
    };

    let roles = load_roles(&db, &session.admin_user_id).await?;
    #[derive(Deserialize)]
    struct MeRow {
        email: String,
        mfa_enabled: i64,
    }
    let profile = db
        .prepare("SELECT email, mfa_enabled FROM admin_users WHERE id = ?1")
        .bind(&[session.admin_user_id.clone().into()])?
        .first::<MeRow>(None)
        .await?;
    let (email, mfa_enabled) = match profile {
        Some(row) => (row.email, row.mfa_enabled != 0),
        None => (String::new(), false),
    };
    #[derive(Serialize)]
    struct MeResponse {
        admin_user_id: String,
        email: String,
        roles: Vec<String>,
        can_write_licenses: bool,
        can_write_products: bool,
        can_write_releases: bool,
        can_write_admins: bool,
        mfa_enabled: bool,
    }
    Response::from_json(&MeResponse {
        can_write_licenses: has_permission(&roles, "licenses.write"),
        can_write_products: has_permission(&roles, "products.write"),
        can_write_releases: has_permission(&roles, "releases.write"),
        can_write_admins: has_permission(&roles, "admins.write"),
        admin_user_id: session.admin_user_id,
        email,
        roles,
        mfa_enabled,
    })
}

#[derive(Deserialize)]
struct MfaFlag {
    mfa_enabled: i64,
}

async fn load_session(db: &D1Database, req: &Request) -> Result<Option<SessionRow>> {
    let token = cookie_value(req, SESSION_COOKIE)?;
    if token.is_empty() || token.starts_with("mfa:") {
        return Ok(None);
    }
    let token_hash = hash_session_token(&token);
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
    let exp = parse_ms(&session.expires_at).unwrap_or(0);
    if session.revoked_at.is_some() || exp < now_ms() {
        return Ok(None);
    }
    let now = now_iso();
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

fn return_password_reset_token(env: &Env) -> bool {
    env.var("PASSWORD_RESET_RETURN_TOKEN")
        .ok()
        .map(|v| v.to_string() == "1")
        .or_else(|| {
            env.secret("PASSWORD_RESET_RETURN_TOKEN")
                .ok()
                .map(|v| v.to_string() == "1")
        })
        .unwrap_or(false)
}

fn password_policy_error() -> Result<Response> {
    error_response(
        400,
        "VALIDATION_FAILED",
        "Password must be at least 12 characters.",
        false,
    )
}

async fn revoke_all_sessions(db: &D1Database, admin_user_id: &str) -> Result<()> {
    db.prepare(
        "UPDATE admin_sessions SET revoked_at = ?1
         WHERE admin_user_id = ?2 AND revoked_at IS NULL",
    )
    .bind(&[now_iso().into(), admin_user_id.into()])?
    .run()
    .await?;
    Ok(())
}

async fn audit(
    db: &D1Database,
    admin_user_id: Option<&str>,
    action: &str,
    entity_id: Option<&str>,
) -> Result<()> {
    db.prepare(
        "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
         VALUES (?1, ?2, ?3, 'admin_user', ?4, ?5)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "audit".into())
            .into(),
        admin_user_id.unwrap_or_default().into(),
        action.into(),
        entity_id.unwrap_or_default().into(),
        now_iso().into(),
    ])?
    .run()
    .await?;
    Ok(())
}

/// Change password for the authenticated admin (requires current password).
pub async fn change_password(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminChangePasswordRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Request body must include current_password and new_password.",
                false,
            );
        }
    };
    if validate_password_strength(&body.new_password).is_err() {
        return password_policy_error();
    }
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
    if user.status != "active"
        || !verify_password(&body.current_password, &user.password_hash).unwrap_or(false)
    {
        return error_response(401, "UNAUTHORIZED", "Current password is incorrect.", false);
    }
    if body.current_password == body.new_password {
        return error_response(
            400,
            "VALIDATION_FAILED",
            "New password must differ from the current password.",
            false,
        );
    }
    let new_hash =
        hash_password(&body.new_password).map_err(|e| Error::RustError(e.to_string()))?;
    db.prepare("UPDATE admin_users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[new_hash.into(), now_iso().into(), user.id.clone().into()])?
        .run()
        .await?;
    revoke_all_sessions(&db, &user.id).await?;
    let _ = audit(
        &db,
        Some(&user.id),
        "admin.password_changed",
        Some(&user.id),
    )
    .await;
    // Re-issue a fresh session so the operator stays signed in after rotation.
    issue_session(&db, &user.id, false).await
}

/// Request a password reset token (always returns a generic acceptance message).
pub async fn forgot_password(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminForgotPasswordRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Request body must include email.",
                false,
            );
        }
    };
    let email = body.email.trim().to_ascii_lowercase();
    if email.is_empty() {
        return error_response(
            400,
            "VALIDATION_FAILED",
            "Request body must include email.",
            false,
        );
    }

    let generic = AdminForgotPasswordResponse {
        status: "accepted".into(),
        message: "If an account exists for that email, a password reset was prepared.".into(),
        reset_token: None,
    };

    let user = db
        .prepare(
            "SELECT id, email, password_hash, status, mfa_enabled, mfa_secret
             FROM admin_users WHERE email = ?1",
        )
        .bind(&[email.clone().into()])?
        .first::<AdminRow>(None)
        .await?;

    let Some(user) = user.filter(|u| u.status == "active") else {
        return Response::from_json(&generic);
    };

    let cutoff = format_iso(now_ms() - FORGOT_WINDOW_SECS * 1000);
    #[derive(Deserialize)]
    struct CountRow {
        c: i64,
    }
    let recent = db
        .prepare(
            "SELECT COUNT(*) as c FROM password_reset_tokens
             WHERE admin_user_id = ?1 AND created_at >= ?2",
        )
        .bind(&[user.id.clone().into(), cutoff.into()])?
        .first::<CountRow>(None)
        .await?
        .map(|r| r.c)
        .unwrap_or(0);
    if recent >= FORGOT_MAX_PER_WINDOW {
        return error_response(
            429,
            "RATE_LIMITED",
            "Too many password reset requests. Try again later.",
            true,
        );
    }

    let token = new_session_token().map_err(|e| Error::RustError(e.to_string()))?;
    let token_hash = hash_session_token(&token);
    let now = now_ms();
    let exp = now + RESET_TOKEN_TTL_SECS * 1000;
    db.prepare(
        "INSERT INTO password_reset_tokens (id, admin_user_id, token_hash, expires_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )
    .bind(&[
        new_session_token()
            .unwrap_or_else(|_| "reset".into())
            .into(),
        user.id.clone().into(),
        token_hash.into(),
        format_iso(exp).into(),
        format_iso(now).into(),
    ])?
    .run()
    .await?;
    let _ = audit(
        &db,
        Some(&user.id),
        "admin.password_reset_requested",
        Some(&user.id),
    )
    .await;

    let expires_iso = format_iso(exp);
    match crate::mailer::send_password_reset(&ctx.env, &user.email, &token, &expires_iso).await {
        Ok(true) => {
            let _ = audit(
                &db,
                Some(&user.id),
                "admin.password_reset_email_sent",
                Some(&user.id),
            )
            .await;
        }
        Ok(false) => {
            // No mailer/webhook configured — local/PoC may still return the token.
            console_log!("password reset: no delivery channel configured");
        }
        Err(e) => {
            console_log!("password reset delivery error: {e}");
            let _ = audit(
                &db,
                Some(&user.id),
                "admin.password_reset_email_failed",
                Some(&user.id),
            )
            .await;
        }
    }

    let mut response = generic;
    if return_password_reset_token(&ctx.env) {
        response.reset_token = Some(token);
    }
    Response::from_json(&response)
}

/// Complete a password reset with a one-time token; revokes all sessions.
pub async fn reset_password(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let body: AdminResetPasswordRequest = match req.json().await {
        Ok(b) => b,
        Err(_) => {
            return error_response(
                400,
                "VALIDATION_FAILED",
                "Request body must include token and new_password.",
                false,
            );
        }
    };
    if body.token.trim().is_empty() {
        return error_response(400, "VALIDATION_FAILED", "Reset token is required.", false);
    }
    if validate_password_strength(&body.new_password).is_err() {
        return password_policy_error();
    }

    let token_hash = hash_session_token(body.token.trim());
    #[derive(Deserialize)]
    struct ResetRow {
        id: String,
        admin_user_id: String,
        expires_at: String,
        used_at: Option<String>,
    }
    let row = db
        .prepare(
            "SELECT id, admin_user_id, expires_at, used_at FROM password_reset_tokens
             WHERE token_hash = ?1",
        )
        .bind(&[token_hash.into()])?
        .first::<ResetRow>(None)
        .await?;
    let Some(row) = row else {
        return error_response(
            401,
            "UNAUTHORIZED",
            "Invalid or expired reset token.",
            false,
        );
    };
    if row.used_at.is_some() {
        return error_response(
            401,
            "UNAUTHORIZED",
            "Invalid or expired reset token.",
            false,
        );
    }
    let exp = parse_ms(&row.expires_at).unwrap_or(0);
    if exp < now_ms() {
        return error_response(
            401,
            "UNAUTHORIZED",
            "Invalid or expired reset token.",
            false,
        );
    }

    let new_hash =
        hash_password(&body.new_password).map_err(|e| Error::RustError(e.to_string()))?;
    db.prepare("UPDATE admin_users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3")
        .bind(&[
            new_hash.into(),
            now_iso().into(),
            row.admin_user_id.clone().into(),
        ])?
        .run()
        .await?;
    db.prepare("UPDATE password_reset_tokens SET used_at = ?1 WHERE id = ?2")
        .bind(&[now_iso().into(), row.id.into()])?
        .run()
        .await?;
    // Invalidate unused sibling tokens for this admin.
    let _ = db
        .prepare(
            "UPDATE password_reset_tokens SET used_at = ?1
             WHERE admin_user_id = ?2 AND used_at IS NULL",
        )
        .bind(&[now_iso().into(), row.admin_user_id.clone().into()])?
        .run()
        .await;
    revoke_all_sessions(&db, &row.admin_user_id).await?;
    let _ = audit(
        &db,
        Some(&row.admin_user_id),
        "admin.password_reset_completed",
        Some(&row.admin_user_id),
    )
    .await;

    let mut res = Response::from_json(&OkMessage {
        status: "password_reset",
    })?;
    clear_session_cookie(&mut res)?;
    Ok(res)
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
        // Fail closed: any lookup error or missing row blocks privileged APIs.
        let mfa_row = match db
            .prepare("SELECT mfa_enabled FROM admin_users WHERE id = ?1")
            .bind(&[session.admin_user_id.clone().into()])
        {
            Ok(stmt) => stmt.first::<MfaFlag>(None).await,
            Err(_) => {
                return Err(
                    error_response(500, "INTERNAL", "MFA enrollment lookup failed.", true).unwrap(),
                )
            }
        };
        match mfa_row {
            Ok(Some(row)) if row.mfa_enabled != 0 => {}
            Ok(Some(_)) | Ok(None) => {
                return Err(error_response(
                    403,
                    "MFA_SETUP_REQUIRED",
                    "Enroll MFA via /api/v1/admin/auth/mfa/setup before using admin APIs.",
                    false,
                )
                .unwrap())
            }
            Err(_) => {
                return Err(
                    error_response(500, "INTERNAL", "MFA enrollment lookup failed.", true).unwrap(),
                )
            }
        }
    }
    if !has_permission(&roles, permission) {
        return Err(error_response(403, "FORBIDDEN", "Missing permission.", false).unwrap());
    }
    Ok(session)
}
