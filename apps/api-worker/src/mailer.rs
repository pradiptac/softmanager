//! Outbound password-reset delivery (Resend and/or webhook).
//! Never returns plaintext tokens in API responses on staging/prod.

use serde::Serialize;
use worker::*;

fn env_str(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .filter(|s| !s.is_empty())
}

/// True when at least one delivery channel is configured.
pub fn delivery_configured(env: &Env) -> bool {
    env_str(env, "RESEND_API_KEY").is_some() || env_str(env, "PASSWORD_RESET_WEBHOOK_URL").is_some()
}

pub fn admin_public_base(env: &Env) -> String {
    env_str(env, "ADMIN_PUBLIC_BASE_URL")
        .unwrap_or_else(|| "https://admin.iotware.store".into())
        .trim_end_matches('/')
        .to_string()
}

fn reset_from(env: &Env) -> String {
    env_str(env, "PASSWORD_RESET_FROM")
        .unwrap_or_else(|| "Softmanager <noreply@iotware.store>".into())
}

#[derive(Serialize)]
struct ResendEmail<'a> {
    from: &'a str,
    to: Vec<&'a str>,
    subject: &'a str,
    html: &'a str,
    text: &'a str,
}

#[derive(Serialize)]
struct ResetWebhookPayload<'a> {
    event: &'a str,
    email: &'a str,
    reset_url: &'a str,
    expires_at: &'a str,
}

/// Deliver a password-reset link. Best-effort: returns Ok(false) when no channel is configured.
pub async fn send_password_reset(
    env: &Env,
    email: &str,
    token: &str,
    expires_at_iso: &str,
) -> Result<bool> {
    let base = admin_public_base(env);
    let reset_url = format!("{base}/reset-password?token={token}");
    let mut delivered = false;

    if let Some(api_key) = env_str(env, "RESEND_API_KEY") {
        let from = reset_from(env);
        let subject = "Reset your Softmanager admin password";
        let text = format!(
            "Reset your Softmanager admin password using this link (expires {expires_at_iso}):\n\n{reset_url}\n\nIf you did not request this, ignore this email."
        );
        let html = format!(
            "<p>Reset your Softmanager admin password:</p>\
             <p><a href=\"{reset_url}\">Set a new password</a></p>\
             <p>This link expires at <strong>{expires_at_iso}</strong>.</p>\
             <p>If you did not request this, you can ignore this email.</p>"
        );
        let body = ResendEmail {
            from: &from,
            to: vec![email],
            subject,
            html: &html,
            text: &text,
        };
        let headers = Headers::new();
        headers.set("Authorization", &format!("Bearer {api_key}"))?;
        headers.set("Content-Type", "application/json")?;
        let init = RequestInit {
            body: Some(wasm_bindgen::JsValue::from_str(
                &serde_json::to_string(&body).map_err(|e| Error::RustError(e.to_string()))?,
            )),
            headers,
            method: Method::Post,
            ..Default::default()
        };
        let req = Request::new_with_init("https://api.resend.com/emails", &init)?;
        let mut res = Fetch::Request(req).send().await?;
        if res.status_code() >= 200 && res.status_code() < 300 {
            delivered = true;
        } else {
            let detail = res.text().await.unwrap_or_default();
            console_log!(
                "password reset Resend failed status={} body={}",
                res.status_code(),
                detail.chars().take(200).collect::<String>()
            );
        }
    }

    if let Some(webhook) = env_str(env, "PASSWORD_RESET_WEBHOOK_URL") {
        let payload = ResetWebhookPayload {
            event: "admin.password_reset_requested",
            email,
            reset_url: &reset_url,
            expires_at: expires_at_iso,
        };
        let headers = Headers::new();
        headers.set("Content-Type", "application/json")?;
        if let Some(secret) = env_str(env, "PASSWORD_RESET_WEBHOOK_SECRET") {
            headers.set("X-Softmanager-Webhook-Secret", &secret)?;
        }
        let init = RequestInit {
            body: Some(wasm_bindgen::JsValue::from_str(
                &serde_json::to_string(&payload).map_err(|e| Error::RustError(e.to_string()))?,
            )),
            headers,
            method: Method::Post,
            ..Default::default()
        };
        let req = Request::new_with_init(&webhook, &init)?;
        let mut res = Fetch::Request(req).send().await?;
        if res.status_code() >= 200 && res.status_code() < 300 {
            delivered = true;
        } else {
            let detail = res.text().await.unwrap_or_default();
            console_log!(
                "password reset webhook failed status={} body={}",
                res.status_code(),
                detail.chars().take(200).collect::<String>()
            );
        }
    }

    Ok(delivered)
}
