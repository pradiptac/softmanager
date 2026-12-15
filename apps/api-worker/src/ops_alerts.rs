//! Hourly ops threshold checks → optional OPS_ALERT_WEBHOOK (Slack/Discord/email bridge).

use serde::Serialize;
use worker::*;

fn env_str(env: &Env, name: &str) -> Option<String> {
    env.secret(name)
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var(name).ok().map(|v| v.to_string()))
        .filter(|s| !s.is_empty())
}

#[derive(Serialize)]
struct AlertPayload<'a> {
    event: &'a str,
    service: &'a str,
    severity: &'a str,
    title: &'a str,
    detail: &'a str,
    validations_ok_24h: i64,
    validation_failures_24h: i64,
    failure_ratio: f64,
}

async fn count_since(db: &D1Database, sql: &str, since: &str) -> Result<i64> {
    #[derive(serde::Deserialize)]
    struct C {
        c: f64,
    }
    Ok(db
        .prepare(sql)
        .bind(&[since.into()])?
        .first::<C>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0))
}

/// Evaluate OPERATIONS.md validation-failure thresholds and notify when configured.
pub async fn run(env: &Env) -> Result<()> {
    let Some(webhook) = env_str(env, "OPS_ALERT_WEBHOOK") else {
        return Ok(());
    };
    let db = env.d1("DB")?;
    let now = crate::timefmt::now_ms();
    let day_ago = format!("{}", now - 86_400_000);

    let ok = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE event_type = 'validation.ok' AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let fail = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE (event_type LIKE '%.denied' OR event_type LIKE 'validation.fail%')
           AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let denom = (ok + fail).max(1) as f64;
    let ratio = fail as f64 / denom;

    let (severity, title) = if ratio > 0.25 && fail >= 5 {
        ("critical", "Validation failures critical (>25% / 24h)")
    } else if ratio > 0.10 && fail >= 5 {
        ("warning", "Validation failures elevated (>10% / 24h)")
    } else {
        return Ok(());
    };

    let payload = AlertPayload {
        event: "ops.validation_failure_ratio",
        service: "softmanager-api",
        severity,
        title,
        detail: &format!(
            "{fail} failures / {ok} ok in 24h ({:.1}%). See Admin → Analytics / System.",
            ratio * 100.0
        ),
        validations_ok_24h: ok,
        validation_failures_24h: fail,
        failure_ratio: ratio,
    };

    let headers = Headers::new();
    headers.set("Content-Type", "application/json")?;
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
    if !(200..300).contains(&res.status_code()) {
        let detail = res.text().await.unwrap_or_default();
        console_log!(
            "ops alert webhook failed status={} body={}",
            res.status_code(),
            detail.chars().take(200).collect::<String>()
        );
    }
    Ok(())
}
