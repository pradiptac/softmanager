//! API Worker HTTP edge.
//!
//! Phase 0–1: health + D1/R2/crypto feasibility routes.
//! Phase 4: admin auth (login/logout/MFA/me).
//! Business logic stays in `crates/*`; handlers only adapt HTTP ↔ domain.

mod admin_activations;
mod admin_analytics;
mod admin_auth;
mod admin_catalog;
mod admin_licenses;
mod admin_ops;
mod admin_releases;
mod admin_signing_keys;
mod admin_system;
mod admin_uploads;
mod client_licenses;
mod client_updates;
mod cors;
mod expire_licenses;
mod lease_signing;
mod mailer;
mod ops_alerts;
mod secrets;
mod timefmt;

use api_contracts::HealthResponse;
use crypto_core::{sha256_hex, verify, KeyPair};
use serde::Serialize;
use worker::*;

fn poc_enabled(env: &Env) -> bool {
    env.var("ALLOW_POC_ROUTES")
        .ok()
        .map(|v| v.to_string() == "1")
        .or_else(|| {
            env.secret("ALLOW_POC_ROUTES")
                .ok()
                .map(|v| v.to_string() == "1")
        })
        .unwrap_or(false)
}

#[derive(Serialize)]
struct D1Response {
    key: String,
    value: String,
    updated_at: String,
}

#[derive(Serialize)]
struct R2Response {
    key: String,
    bytes: usize,
    sha256: String,
    body: String,
}

#[derive(Serialize)]
struct CryptoResponse {
    public_key_hex: String,
    message: String,
    signature_hex: String,
    verified: bool,
    random_hex: String,
    sha256_of_message: String,
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let method = req.method();
    let origin = req.headers().get("Origin")?.unwrap_or_default();
    if method == Method::Options {
        return cors::preflight(&req, &env);
    }
    let res = Router::new()
        .get_async("/health", |_req, _ctx| async move {
            Response::from_json(&HealthResponse {
                status: "ok".into(),
                service: "softmanager-api".into(),
                phase: "26".into(),
                version: Some("1.1.0".into()),
            })
        })
        .get_async("/health/ready", |_req, ctx| async move {
            #[derive(Serialize)]
            struct Ready {
                status: &'static str,
                service: &'static str,
                d1: &'static str,
                artifacts: &'static str,
            }
            let d1_ok = match ctx.env.d1("DB") {
                Ok(db) => db
                    .prepare("SELECT 1 as c")
                    .first::<serde_json::Value>(None)
                    .await
                    .is_ok(),
                Err(_) => false,
            };
            let r2_ok = ctx.env.bucket("ARTIFACTS").is_ok();
            let status = if d1_ok && r2_ok { "ready" } else { "degraded" };
            let code = if d1_ok && r2_ok { 200 } else { 503 };
            let res = Response::from_json(&Ready {
                status,
                service: "softmanager-api",
                d1: if d1_ok { "ok" } else { "error" },
                artifacts: if r2_ok { "ok" } else { "error" },
            })?;
            Ok(res.with_status(code))
        })
        .post_async("/api/v1/admin/auth/login", admin_auth::login)
        .post_async("/api/v1/admin/auth/logout", admin_auth::logout)
        .post_async("/api/v1/admin/auth/mfa/verify", admin_auth::mfa_verify)
        .post_async("/api/v1/admin/auth/mfa/setup", admin_auth::mfa_setup)
        .post_async("/api/v1/admin/auth/mfa/confirm", admin_auth::mfa_confirm)
        .post_async(
            "/api/v1/admin/auth/password/change",
            admin_auth::change_password,
        )
        .post_async(
            "/api/v1/admin/auth/password/forgot",
            admin_auth::forgot_password,
        )
        .post_async(
            "/api/v1/admin/auth/password/reset",
            admin_auth::reset_password,
        )
        .get_async("/api/v1/admin/auth/me", admin_auth::me)
        .get_async("/api/v1/admin/products", admin_catalog::list_products)
        .post_async("/api/v1/admin/products", admin_catalog::create_product)
        .get_async("/api/v1/admin/platforms", admin_ops::list_platforms)
        .post_async("/api/v1/admin/platforms", admin_ops::create_platform)
        .get_async("/api/v1/admin/license-plans", admin_ops::list_plans)
        .post_async("/api/v1/admin/license-plans", admin_ops::create_plan)
        .post_async("/api/v1/admin/license-plans/:id", admin_ops::update_plan)
        .get_async("/api/v1/admin/customers", admin_catalog::list_customers)
        .post_async("/api/v1/admin/customers", admin_catalog::create_customer)
        .post_async(
            "/api/v1/admin/customers/:id",
            admin_catalog::update_customer,
        )
        .get_async("/api/v1/admin/licenses", admin_licenses::list_licenses)
        .post_async("/api/v1/admin/licenses", admin_licenses::issue_license)
        .get_async("/api/v1/admin/licenses/:id", admin_licenses::get_license)
        .post_async(
            "/api/v1/admin/licenses/:id/suspend",
            admin_licenses::suspend_license,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/resume",
            admin_licenses::resume_license,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/revoke",
            admin_licenses::revoke_license,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/renew",
            admin_licenses::renew_license,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/entitlements",
            admin_licenses::replace_entitlements,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/update-entitlement",
            admin_licenses::patch_update_entitlement,
        )
        .post_async(
            "/api/v1/admin/licenses/:id/transfer",
            admin_licenses::transfer_license,
        )
        .get_async(
            "/api/v1/admin/licenses/:id/events",
            admin_licenses::list_license_events,
        )
        .post_async(
            "/api/v1/admin/licenses/expire-reconcile",
            admin_licenses::expire_reconcile,
        )
        .get_async(
            "/api/v1/admin/activations",
            admin_activations::list_activations,
        )
        .post_async(
            "/api/v1/admin/activations/:id/deactivate",
            admin_activations::admin_deactivate,
        )
        .post_async(
            "/api/v1/admin/activations/:id/transfer",
            admin_activations::transfer_device,
        )
        .post_async("/api/v1/licenses/activate", client_licenses::activate)
        .post_async("/api/v1/licenses/validate", client_licenses::validate)
        .post_async("/api/v1/licenses/deactivate", client_licenses::deactivate)
        .post_async("/api/v1/updates/check", client_updates::check_updates)
        .post_async(
            "/api/v1/updates/download-authorize",
            client_updates::download_authorize,
        )
        .get_async(
            "/api/v1/updates/download/:token",
            client_updates::download_with_token,
        )
        .post_async(
            "/api/v1/client/update-result",
            client_updates::report_update_result,
        )
        .get_async(
            "/api/v1/admin/analytics/summary",
            admin_analytics::analytics_summary,
        )
        .get_async(
            "/api/v1/admin/system/status",
            admin_system::system_status,
        )
        .get_async(
            "/api/v1/admin/system/diagnostics",
            admin_system::system_diagnostics,
        )
        .get_async("/api/v1/admin/audit", admin_analytics::list_audit)
        .get_async("/api/v1/admin/audit/export", admin_analytics::export_audit)
        .get_async("/api/v1/keys/lease", admin_signing_keys::list_public_keys)
        .get_async(
            "/api/v1/admin/signing-keys",
            admin_signing_keys::admin_list_keys,
        )
        .post_async(
            "/api/v1/admin/signing-keys/publish",
            admin_signing_keys::publish_active_key,
        )
        .post_async(
            "/api/v1/admin/signing-keys/:key_id/retire",
            admin_signing_keys::retire_key,
        )
        .get_async("/api/v1/admin/uploads", admin_uploads::list_uploads)
        .post_async("/api/v1/admin/uploads/authorize", admin_uploads::authorize_upload)
        .post_async("/api/v1/admin/uploads/purge", admin_uploads::purge_uploads)
        .put_async(
            "/api/v1/admin/uploads/:id/content",
            admin_uploads::put_upload_content,
        )
        .post_async(
            "/api/v1/admin/uploads/:id/complete",
            admin_uploads::complete_upload,
        )
        .get_async("/api/v1/admin/channels", admin_releases::list_channels)
        .post_async("/api/v1/admin/channels", admin_ops::create_channel)
        .post_async(
            "/api/v1/admin/channels/:id/status",
            admin_ops::set_channel_status,
        )
        .get_async("/api/v1/admin/admins", admin_ops::list_admins)
        .post_async("/api/v1/admin/admins", admin_ops::create_admin)
        .get_async("/api/v1/admin/roles", admin_ops::list_roles)
        .post_async(
            "/api/v1/admin/admins/:id/status",
            admin_ops::set_admin_status,
        )
        .post_async("/api/v1/admin/admins/:id/role", admin_ops::set_admin_role)
        .get_async("/api/v1/admin/releases", admin_releases::list_releases)
        .post_async("/api/v1/admin/releases", admin_releases::create_release)
        .post_async(
            "/api/v1/admin/releases/:id/files",
            admin_releases::attach_file,
        )
        .post_async(
            "/api/v1/admin/releases/:id/deltas",
            admin_releases::register_delta,
        )
        .post_async(
            "/api/v1/admin/releases/:id/validate",
            admin_releases::validate_release,
        )
        .post_async(
            "/api/v1/admin/releases/:id/publish",
            admin_releases::publish_release,
        )
        .post_async(
            "/api/v1/admin/releases/:id/disable",
            admin_releases::disable_release,
        )
        .post_async(
            "/api/v1/admin/releases/:id/rollback",
            admin_releases::rollback_release,
        )
        .post_async(
            "/api/v1/admin/releases/:id/rollout",
            admin_releases::set_rollout,
        )
        .get_async(
            "/api/v1/admin/update-results",
            admin_licenses::list_update_results,
        )
        .get_async("/poc/d1", |req, ctx| async move {
            if !poc_enabled(&ctx.env) {
                return Response::error("not found", 404);
            }
            let _ = req;
            let db = ctx.env.d1("DB")?;
            let now = format!("{}", Date::now().as_millis());
            let key = "phase0";
            let value = format!("hello-from-d1@{now}");

            db.prepare(
                "INSERT INTO poc_kv (key, value, updated_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            )
            .bind(&[key.into(), value.clone().into(), now.clone().into()])?
            .run()
            .await?;

            let row = db
                .prepare("SELECT key, value, updated_at FROM poc_kv WHERE key = ?1")
                .bind(&[key.into()])?
                .first::<D1Row>(None)
                .await?
                .ok_or_else(|| Error::RustError("poc_kv row missing after insert".into()))?;

            Response::from_json(&D1Response {
                key: row.key,
                value: row.value,
                updated_at: row.updated_at,
            })
        })
        .get_async("/poc/r2", |req, ctx| async move {
            if !poc_enabled(&ctx.env) {
                return Response::error("not found", 404);
            }
            let _ = req;
            let bucket = ctx.env.bucket("ARTIFACTS")?;
            let object_key = "poc/phase0.txt";
            let payload = b"softmanager-phase0-r2-object";

            bucket
                .put(object_key, payload.to_vec())
                .http_metadata(HttpMetadata {
                    content_type: Some("text/plain".into()),
                    ..Default::default()
                })
                .execute()
                .await?;

            let object = bucket
                .get(object_key)
                .execute()
                .await?
                .ok_or_else(|| Error::RustError("R2 object missing after put".into()))?;

            let body = object.body().ok_or_else(|| {
                Error::RustError("R2 object returned without body".into())
            })?;
            let bytes = body.bytes().await?;
            let text = String::from_utf8_lossy(&bytes).into_owned();

            Response::from_json(&R2Response {
                key: object_key.into(),
                bytes: bytes.len(),
                sha256: sha256_hex(&bytes),
                body: text,
            })
        })
        .get_async("/poc/crypto", |req, ctx| async move {
            if !poc_enabled(&ctx.env) {
                return Response::error("not found", 404);
            }
            let _ = (req, ctx);
            let kp = KeyPair::generate();
            let message = b"phase-0-ed25519-poc";
            let signature = kp.sign(message);
            let verified = verify(&kp.public_key_bytes(), message, &signature);

            let mut random = [0u8; 16];
            crypto_core::fill_random(&mut random)
                .map_err(|e| Error::RustError(format!("getrandom failed: {e}")))?;

            Response::from_json(&CryptoResponse {
                public_key_hex: kp.public_key_hex(),
                message: String::from_utf8_lossy(message).into_owned(),
                signature_hex: hex::encode(signature),
                verified,
                random_hex: hex::encode(random),
                sha256_of_message: sha256_hex(message),
            })
        })
        .get_async("/", |_req, _ctx| async move {
            Response::ok("softmanager API — try /health")
        })
        .run(req, env.clone())
        .await?;
    cors::apply_cors_origin(&origin, &env, res)
}

#[event(scheduled)]
pub async fn scheduled(_event: ScheduledEvent, env: Env, _ctx: ScheduleContext) {
    let _ = expire_licenses::run(&env).await;
    let _ = ops_alerts::run(&env).await;
}

#[derive(serde::Deserialize)]
struct D1Row {
    key: String,
    value: String,
    updated_at: String,
}
