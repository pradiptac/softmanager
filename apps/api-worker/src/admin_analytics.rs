//! Admin analytics, audit history, and export (Phase 17).
//! Never returns secrets, license keys, private URLs, or credentials.

use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;

#[derive(Serialize)]
struct CountRow {
    label: String,
    count: i64,
}

#[derive(Serialize)]
struct AnalyticsSummary {
    products: i64,
    customers: i64,
    licenses_by_status: Vec<CountRow>,
    activations_active: i64,
    validations_ok_24h: i64,
    validation_failures_24h: i64,
    releases_by_channel: Vec<CountRow>,
    download_authorizations_24h: i64,
    update_results_24h: i64,
    artifact_uploads: i64,
    notes: Vec<&'static str>,
}

async fn count_sql(db: &D1Database, sql: &str) -> Result<i64> {
    #[derive(Deserialize)]
    struct C {
        c: f64,
    }
    Ok(db
        .prepare(sql)
        .first::<C>(None)
        .await?
        .map(|r| r.c as i64)
        .unwrap_or(0))
}

async fn count_since(db: &D1Database, sql: &str, since: &str) -> Result<i64> {
    #[derive(Deserialize)]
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

pub async fn analytics_summary(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "audit.read").await {
        return Ok(res);
    }

    let products = count_sql(&db, "SELECT COUNT(*) as c FROM products").await?;
    let customers = count_sql(&db, "SELECT COUNT(*) as c FROM customers").await?;
    let activations_active = count_sql(
        &db,
        "SELECT COUNT(*) as c FROM license_activations WHERE status = 'active'",
    )
    .await?;
    let artifact_uploads = count_sql(&db, "SELECT COUNT(*) as c FROM artifact_uploads").await?;

    let now = Date::now().as_millis() as i64;
    let day_ago = format!("{}", now - 86_400_000);

    let validations_ok_24h = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE event_type = 'validation.ok' AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let validation_failures_24h = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE (event_type LIKE '%.denied' OR event_type LIKE 'validation.fail%')
           AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let download_authorizations_24h = count_since(
        &db,
        "SELECT COUNT(*) as c FROM download_tokens WHERE created_at >= ?1",
        &day_ago,
    )
    .await?;
    let update_results_24h = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE event_type = 'update.result' AND created_at >= ?1",
        &day_ago,
    )
    .await?;

    #[derive(Deserialize)]
    struct StatusCount {
        status: String,
        c: f64,
    }
    let licenses_by_status = db
        .prepare("SELECT status, COUNT(*) as c FROM licenses GROUP BY status")
        .all()
        .await?
        .results::<StatusCount>()?
        .into_iter()
        .map(|r| CountRow {
            label: r.status,
            count: r.c as i64,
        })
        .collect();

    #[derive(Deserialize)]
    struct ChanCount {
        channel_code: String,
        c: f64,
    }
    let releases_by_channel = db
        .prepare(
            "SELECT c.channel_code, COUNT(*) as c
             FROM releases r
             JOIN release_channels c ON c.id = r.channel_id
             WHERE r.status = 'published'
             GROUP BY c.channel_code",
        )
        .all()
        .await?
        .results::<ChanCount>()?
        .into_iter()
        .map(|r| CountRow {
            label: r.channel_code,
            count: r.c as i64,
        })
        .collect();

    Response::from_json(&AnalyticsSummary {
        products,
        customers,
        licenses_by_status,
        activations_active,
        validations_ok_24h,
        validation_failures_24h,
        releases_by_channel,
        download_authorizations_24h,
        update_results_24h,
        artifact_uploads,
        notes: vec![
            "Metrics are D1-derived; R2 byte usage is not exposed via the Worker binding.",
            "Audit/export never includes secrets, license keys, or private download URLs.",
        ],
    })
}

#[derive(Deserialize, Serialize)]
struct AuditRow {
    id: String,
    admin_user_id: Option<String>,
    action: String,
    entity_type: String,
    entity_id: Option<String>,
    request_id: Option<String>,
    created_at: String,
}

fn query_param(url: &Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

pub async fn list_audit(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "audit.read").await {
        return Ok(res);
    }

    let url = req.url()?;
    let action = query_param(&url, "action").unwrap_or_default();
    let entity_type = query_param(&url, "entity_type").unwrap_or_default();
    let since = query_param(&url, "since").unwrap_or_default();
    let until = query_param(&url, "until").unwrap_or_default();
    let limit = query_param(&url, "limit")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(50)
        .clamp(1, 200) as f64;
    let offset = query_param(&url, "offset")
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(0)
        .max(0) as f64;

    // Empty-string filters are ignored via OR ? = ''.
    let rows = db
        .prepare(
            "SELECT id, admin_user_id, action, entity_type, entity_id, request_id, created_at
             FROM audit_logs
             WHERE (?1 = '' OR action = ?1)
               AND (?2 = '' OR entity_type = ?2)
               AND (?3 = '' OR created_at >= ?3)
               AND (?4 = '' OR created_at <= ?4)
             ORDER BY created_at DESC
             LIMIT ?5 OFFSET ?6",
        )
        .bind(&[
            action.into(),
            entity_type.into(),
            since.into(),
            until.into(),
            limit.into(),
            offset.into(),
        ])?
        .all()
        .await?
        .results::<AuditRow>()?;

    #[derive(Serialize)]
    struct List {
        items: Vec<AuditRow>,
        limit: i64,
        offset: i64,
    }
    Response::from_json(&List {
        items: rows,
        limit: limit as i64,
        offset: offset as i64,
    })
}

pub async fn export_audit(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "audit.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let since = query_param(&url, "since").unwrap_or_default();
    let until = query_param(&url, "until").unwrap_or_default();

    #[derive(Deserialize)]
    struct Raw {
        id: String,
        admin_user_id: Option<String>,
        action: String,
        entity_type: String,
        entity_id: Option<String>,
        request_id: Option<String>,
        before_json: Option<String>,
        after_json: Option<String>,
        created_at: String,
    }
    let rows = db
        .prepare(
            "SELECT id, admin_user_id, action, entity_type, entity_id, request_id,
                    before_json, after_json, created_at
             FROM audit_logs
             WHERE (?1 = '' OR created_at >= ?1)
               AND (?2 = '' OR created_at <= ?2)
             ORDER BY created_at DESC
             LIMIT 1000",
        )
        .bind(&[since.into(), until.into()])?
        .all()
        .await?
        .results::<Raw>()?;

    #[derive(Serialize)]
    struct ExportRow {
        id: String,
        admin_user_id: Option<String>,
        action: String,
        entity_type: String,
        entity_id: Option<String>,
        request_id: Option<String>,
        before_json: &'static str,
        after_json: &'static str,
        created_at: String,
    }
    let items: Vec<ExportRow> = rows
        .into_iter()
        .map(|r| {
            let before = if r.before_json.as_deref().unwrap_or("").is_empty() {
                "{}"
            } else {
                "{\"redacted\":true}"
            };
            let after = if r.after_json.as_deref().unwrap_or("").is_empty() {
                "{}"
            } else {
                "{\"redacted\":true}"
            };
            ExportRow {
                id: r.id,
                admin_user_id: r.admin_user_id,
                action: r.action,
                entity_type: r.entity_type,
                entity_id: r.entity_id,
                request_id: r.request_id,
                before_json: before,
                after_json: after,
                created_at: r.created_at,
            }
        })
        .collect();

    #[derive(Serialize)]
    struct Out {
        items: Vec<ExportRow>,
        redacted: bool,
        retention_days: i64,
    }
    Response::from_json(&Out {
        items,
        redacted: true,
        retention_days: 90,
    })
}
