//! Admin system status: server health, storage usage, and data I/O (Phase 24).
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
struct Suggestion {
    severity: &'static str,
    title: String,
    detail: String,
}

#[derive(Serialize)]
struct ServerInfo {
    status: String,
    service: String,
    version: String,
    phase: String,
    worker_name: String,
    runtime: &'static str,
    region_hint: String,
    require_admin_mfa: bool,
    password_reset_return_token: bool,
    d1_bound: bool,
    r2_bound: bool,
    checked_at_ms: i64,
    suggestions: Vec<Suggestion>,
}

#[derive(Serialize)]
struct StorageInfo {
    uploads_total: i64,
    uploads_by_status: Vec<CountRow>,
    bytes_verified: i64,
    bytes_pending: i64,
    bytes_failed: i64,
    object_keys: i64,
    releases_with_files: i64,
    notes: Vec<&'static str>,
    suggestions: Vec<Suggestion>,
}

#[derive(Serialize)]
struct IoInfo {
    window: &'static str,
    validations_ok: i64,
    validations_failed: i64,
    download_authorizations: i64,
    update_results: i64,
    audit_events: i64,
    activation_attempts: i64,
    uploads_completed: i64,
    license_events: i64,
    notes: Vec<&'static str>,
    suggestions: Vec<Suggestion>,
}

#[derive(Serialize)]
struct SystemStatus {
    server: ServerInfo,
    storage: StorageInfo,
    io: IoInfo,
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

async fn sum_sql(db: &D1Database, sql: &str) -> Result<i64> {
    #[derive(Deserialize)]
    struct S {
        s: Option<f64>,
    }
    Ok(db
        .prepare(sql)
        .first::<S>(None)
        .await?
        .and_then(|r| r.s)
        .map(|v| v as i64)
        .unwrap_or(0))
}

fn env_flag(env: &Env, name: &str) -> bool {
    env.var(name)
        .ok()
        .map(|v| v.to_string())
        .or_else(|| env.secret(name).ok().map(|v| v.to_string()))
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

fn worker_name(env: &Env) -> String {
    env.var("WORKER_NAME")
        .ok()
        .map(|v| v.to_string())
        .unwrap_or_else(|| "softmanager-api".into())
}

pub async fn system_status(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "audit.read").await {
        return Ok(res);
    }

    let now = Date::now().as_millis() as i64;
    let day_ago = format!("{}", now - 86_400_000);

    let d1_bound = true;
    let r2_bound = ctx.env.bucket("ARTIFACTS").is_ok();
    let require_mfa = env_flag(&ctx.env, "REQUIRE_ADMIN_MFA");
    let reset_token = env_flag(&ctx.env, "PASSWORD_RESET_RETURN_TOKEN");

    let cf_ray = req.headers().get("cf-ray")?.unwrap_or_else(|| "n/a".into());
    let region_hint = cf_ray
        .split('-')
        .nth(1)
        .unwrap_or("cloudflare-edge")
        .to_string();

    let validations_ok = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE event_type = 'validation.ok' AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let validations_failed = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE (event_type LIKE '%.denied' OR event_type LIKE 'validation.fail%')
           AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let download_authorizations = count_since(
        &db,
        "SELECT COUNT(*) as c FROM download_tokens WHERE created_at >= ?1",
        &day_ago,
    )
    .await?;
    let update_results = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events
         WHERE event_type = 'update.result' AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let audit_events = count_since(
        &db,
        "SELECT COUNT(*) as c FROM audit_logs WHERE created_at >= ?1",
        &day_ago,
    )
    .await?;
    let activation_attempts = count_since(
        &db,
        "SELECT COUNT(*) as c FROM activation_attempts WHERE created_at >= ?1",
        &day_ago,
    )
    .await
    .unwrap_or(0);
    let uploads_completed = count_since(
        &db,
        "SELECT COUNT(*) as c FROM artifact_uploads
         WHERE status IN ('verified','uploaded') AND created_at >= ?1",
        &day_ago,
    )
    .await?;
    let license_events = count_since(
        &db,
        "SELECT COUNT(*) as c FROM license_events WHERE created_at >= ?1",
        &day_ago,
    )
    .await?;

    let uploads_total = count_sql(&db, "SELECT COUNT(*) as c FROM artifact_uploads").await?;
    let object_keys = count_sql(
        &db,
        "SELECT COUNT(*) as c FROM artifact_uploads WHERE object_key IS NOT NULL AND object_key != ''",
    )
    .await?;
    let releases_with_files = count_sql(
        &db,
        "SELECT COUNT(DISTINCT release_id) as c FROM release_files",
    )
    .await?;

    #[derive(Deserialize)]
    struct StatusCount {
        status: String,
        c: f64,
    }
    let uploads_by_status = db
        .prepare("SELECT status, COUNT(*) as c FROM artifact_uploads GROUP BY status")
        .all()
        .await?
        .results::<StatusCount>()?
        .into_iter()
        .map(|r| CountRow {
            label: r.status,
            count: r.c as i64,
        })
        .collect::<Vec<_>>();

    let bytes_verified = sum_sql(
        &db,
        "SELECT SUM(actual_size) as s FROM artifact_uploads WHERE status = 'verified'",
    )
    .await?;
    let bytes_pending = sum_sql(
        &db,
        "SELECT SUM(COALESCE(actual_size, expected_size, 0)) as s
         FROM artifact_uploads WHERE status IN ('pending','uploaded')",
    )
    .await?;
    let bytes_failed = sum_sql(
        &db,
        "SELECT SUM(COALESCE(actual_size, expected_size, 0)) as s
         FROM artifact_uploads WHERE status IN ('failed','orphaned','expired')",
    )
    .await?;

    let mut server_suggestions = Vec::new();
    if !require_mfa {
        server_suggestions.push(Suggestion {
            severity: "warn",
            title: "Admin MFA not required".into(),
            detail:
                "Set REQUIRE_ADMIN_MFA=1 on production Workers to enforce TOTP for administrators."
                    .into(),
        });
    }
    if reset_token {
        server_suggestions.push(Suggestion {
            severity: "warn",
            title: "Password reset tokens returned in API".into(),
            detail: "PASSWORD_RESET_RETURN_TOKEN is enabled. Disable once email delivery is wired."
                .into(),
        });
    }
    if !crate::mailer::delivery_configured(&ctx.env) {
        server_suggestions.push(Suggestion {
            severity: "warn",
            title: "Password-reset mailer not configured".into(),
            detail: "Set RESEND_API_KEY (and PASSWORD_RESET_FROM) or PASSWORD_RESET_WEBHOOK_URL so forgot-password emails are delivered."
                .into(),
        });
    }
    if !r2_bound {
        server_suggestions.push(Suggestion {
            severity: "critical",
            title: "R2 ARTIFACTS binding missing".into(),
            detail: "Uploads and release artifacts cannot be stored without the ARTIFACTS bucket binding."
                .into(),
        });
    }
    if validations_failed > validations_ok && validations_failed > 10 {
        server_suggestions.push(Suggestion {
            severity: "warn",
            title: "Validation failures exceed successes (24h)".into(),
            detail: format!(
                "{validations_failed} failures vs {validations_ok} ok — check license keys, clocks, and seat limits."
            ),
        });
    }
    if server_suggestions.is_empty() {
        server_suggestions.push(Suggestion {
            severity: "good",
            title: "Control plane looks healthy".into(),
            detail:
                "Health endpoint is ok, core bindings are present, and no critical alerts fired."
                    .into(),
        });
    }

    let mut storage_suggestions = Vec::new();
    let orphaned = uploads_by_status
        .iter()
        .find(|r| r.label == "orphaned" || r.label == "expired" || r.label == "failed")
        .map(|r| r.count)
        .unwrap_or(0);
    if orphaned > 0 {
        storage_suggestions.push(Suggestion {
            severity: "warn",
            title: "Unclean upload sessions".into(),
            detail: format!(
                "{orphaned} upload(s) are failed/expired/orphaned. Review Uploads and prune stale R2 objects."
            ),
        });
    }
    let pending = uploads_by_status
        .iter()
        .find(|r| r.label == "pending")
        .map(|r| r.count)
        .unwrap_or(0);
    if pending > 20 {
        storage_suggestions.push(Suggestion {
            severity: "warn",
            title: "Many pending uploads".into(),
            detail: format!(
                "{pending} pending sessions — clients may be abandoning uploads before complete."
            ),
        });
    }
    if uploads_total == 0 {
        storage_suggestions.push(Suggestion {
            severity: "info",
            title: "No artifacts yet".into(),
            detail: "Upload a build under Releases → Uploads, then attach it to a draft release."
                .into(),
        });
    }
    if storage_suggestions.is_empty() {
        storage_suggestions.push(Suggestion {
            severity: "good",
            title: "Artifact storage is orderly".into(),
            detail: "Verified objects dominate; no large backlog of pending or failed sessions."
                .into(),
        });
    }

    let mut io_suggestions = Vec::new();
    let total_io = validations_ok
        + validations_failed
        + download_authorizations
        + update_results
        + uploads_completed;
    if total_io == 0 {
        io_suggestions.push(Suggestion {
            severity: "info",
            title: "Quiet last 24 hours".into(),
            detail: "No validation, download, update, or upload activity recorded in the last day."
                .into(),
        });
    }
    if download_authorizations > 0 && update_results == 0 {
        io_suggestions.push(Suggestion {
            severity: "info",
            title: "Downloads without update results".into(),
            detail: "Clients are authorizing downloads but not reporting update.result events yet."
                .into(),
        });
    }
    if validations_failed > 0 {
        let rate = if validations_ok + validations_failed > 0 {
            (validations_failed as f64) * 100.0 / ((validations_ok + validations_failed) as f64)
        } else {
            0.0
        };
        // Align with docs/OPERATIONS.md: warn >10%, critical >25%.
        if rate > 25.0 {
            io_suggestions.push(Suggestion {
                severity: "critical",
                title: format!("Critical validation failure rate ({rate:.0}%)"),
                detail: "Inspect license_events and activation_attempts for denial reasons.".into(),
            });
        } else if rate > 10.0 {
            io_suggestions.push(Suggestion {
                severity: "warn",
                title: format!("High validation failure rate ({rate:.0}%)"),
                detail: "Inspect license_events and activation_attempts for denial reasons.".into(),
            });
        }
    }
    if io_suggestions.is_empty() {
        io_suggestions.push(Suggestion {
            severity: "good",
            title: "I/O mix looks normal".into(),
            detail: "Input (uploads/activations) and output (validations/downloads/updates) are within expected bounds."
                .into(),
        });
    }

    Response::from_json(&SystemStatus {
        server: ServerInfo {
            status: "ok".into(),
            service: "softmanager-api".into(),
            version: "1.0.0".into(),
            phase: "24".into(),
            worker_name: worker_name(&ctx.env),
            runtime: "cloudflare-workers",
            region_hint,
            require_admin_mfa: require_mfa,
            password_reset_return_token: reset_token,
            d1_bound,
            r2_bound,
            checked_at_ms: now,
            suggestions: server_suggestions,
        },
        storage: StorageInfo {
            uploads_total,
            uploads_by_status,
            bytes_verified,
            bytes_pending,
            bytes_failed,
            object_keys,
            releases_with_files,
            notes: vec![
                "Byte totals come from artifact_uploads.actual_size / expected_size in D1.",
                "Cloudflare R2 does not expose bucket-wide usage through the Worker binding.",
            ],
            suggestions: storage_suggestions,
        },
        io: IoInfo {
            window: "24h",
            validations_ok,
            validations_failed,
            download_authorizations,
            update_results,
            audit_events,
            activation_attempts,
            uploads_completed,
            license_events,
            notes: vec![
                "Input ≈ uploads completed + activation attempts.",
                "Output ≈ validations, download authorizations, and update results.",
            ],
            suggestions: io_suggestions,
        },
    })
}

#[derive(Serialize)]
struct DiagnosticEntry {
    id: String,
    created_at: String,
    source: String,
    severity: String,
    category: String,
    summary: String,
    detail: String,
    entity_type: Option<String>,
    entity_id: Option<String>,
    request_id: Option<String>,
}

#[derive(Serialize)]
struct DiagnosticsResponse {
    generated_at_ms: i64,
    window_hours: i64,
    items: Vec<DiagnosticEntry>,
    notes: Vec<&'static str>,
}

fn severity_for_license_event(event_type: &str, event_result: &str) -> &'static str {
    let t = event_type.to_lowercase();
    let r = event_result.to_lowercase();
    if t.contains("fail")
        || t.contains("denied")
        || r.contains("fail")
        || r.contains("denied")
        || r.contains("error")
    {
        return "error";
    }
    if t.contains("suspend") || t.contains("revoke") || r.contains("warn") {
        return "warn";
    }
    "info"
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max).collect();
    out.push('…');
    out
}

/// Unified diagnostic stream for bug fixing (license events, activation attempts, upload errors, audit).
pub async fn system_diagnostics(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "audit.read").await {
        return Ok(res);
    }

    let url = req.url()?;
    let hours = url
        .query_pairs()
        .find(|(k, _)| k == "hours")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(72)
        .clamp(1, 168);
    let limit = url
        .query_pairs()
        .find(|(k, _)| k == "limit")
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(200)
        .clamp(1, 500);

    let now = Date::now().as_millis() as i64;
    let since = format!("{}", now - hours * 3_600_000);
    let per_source = (limit / 4).max(25) as f64;

    let mut items: Vec<DiagnosticEntry> = Vec::new();

    #[derive(Deserialize)]
    struct LicenseEventRow {
        id: String,
        license_id: String,
        activation_id: Option<String>,
        event_type: String,
        event_result: String,
        request_id: Option<String>,
        created_at: String,
    }
    let license_rows = db
        .prepare(
            "SELECT id, license_id, activation_id, event_type, event_result, request_id, created_at
             FROM license_events
             WHERE created_at >= ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )
        .bind(&[since.clone().into(), per_source.into()])?
        .all()
        .await?
        .results::<LicenseEventRow>()
        .unwrap_or_default();
    for r in license_rows {
        let sev = severity_for_license_event(&r.event_type, &r.event_result);
        items.push(DiagnosticEntry {
            id: format!("le:{}", r.id),
            created_at: r.created_at,
            source: "license_events".into(),
            severity: sev.into(),
            category: r.event_type.clone(),
            summary: format!("{} → {}", r.event_type, truncate(&r.event_result, 80)),
            detail: format!(
                "license={} activation={}",
                truncate(&r.license_id, 12),
                r.activation_id
                    .as_deref()
                    .map(|a| truncate(a, 12))
                    .unwrap_or_else(|| "—".into())
            ),
            entity_type: Some("license".into()),
            entity_id: Some(r.license_id),
            request_id: r.request_id,
        });
    }

    #[derive(Deserialize)]
    struct AttemptRow {
        id: String,
        fingerprint_hash: String,
        success: f64,
        created_at: String,
    }
    let attempt_rows = db
        .prepare(
            "SELECT id, fingerprint_hash, success, created_at
             FROM activation_attempts
             WHERE created_at >= ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )
        .bind(&[since.clone().into(), per_source.into()])?
        .all()
        .await;
    if let Ok(rows) = attempt_rows {
        for r in rows.results::<AttemptRow>().unwrap_or_default() {
            let ok = r.success as i64 == 1;
            items.push(DiagnosticEntry {
                id: format!("aa:{}", r.id),
                created_at: r.created_at,
                source: "activation_attempts".into(),
                severity: if ok { "info".into() } else { "warn".into() },
                category: if ok {
                    "activation.ok".into()
                } else {
                    "activation.fail".into()
                },
                summary: if ok {
                    "Activation attempt succeeded".into()
                } else {
                    "Activation attempt failed (rate-limit / invalid)".into()
                },
                detail: format!("fingerprint={}", truncate(&r.fingerprint_hash, 16)),
                entity_type: Some("activation_attempt".into()),
                entity_id: Some(r.id),
                request_id: None,
            });
        }
    }

    #[derive(Deserialize)]
    struct UploadErrRow {
        id: String,
        file_name: String,
        status: String,
        error_message: Option<String>,
        created_at: String,
        completed_at: Option<String>,
    }
    let upload_rows = db
        .prepare(
            "SELECT id, file_name, status, error_message, created_at, completed_at
             FROM artifact_uploads
             WHERE created_at >= ?1
               AND (status IN ('failed','orphaned','expired') OR error_message IS NOT NULL)
             ORDER BY created_at DESC
             LIMIT ?2",
        )
        .bind(&[since.clone().into(), per_source.into()])?
        .all()
        .await?
        .results::<UploadErrRow>()
        .unwrap_or_default();
    for r in upload_rows {
        items.push(DiagnosticEntry {
            id: format!("up:{}", r.id),
            created_at: r.completed_at.unwrap_or(r.created_at.clone()),
            source: "artifact_uploads".into(),
            severity: "error".into(),
            category: format!("upload.{}", r.status),
            summary: format!("{} ({})", r.file_name, r.status),
            detail: truncate(
                r.error_message.as_deref().unwrap_or("no error_message"),
                200,
            ),
            entity_type: Some("upload".into()),
            entity_id: Some(r.id),
            request_id: None,
        });
    }

    #[derive(Deserialize)]
    struct AuditRow {
        id: String,
        action: String,
        entity_type: String,
        entity_id: Option<String>,
        request_id: Option<String>,
        created_at: String,
    }
    let audit_rows = db
        .prepare(
            "SELECT id, action, entity_type, entity_id, request_id, created_at
             FROM audit_logs
             WHERE created_at >= ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )
        .bind(&[since.into(), per_source.into()])?
        .all()
        .await?
        .results::<AuditRow>()
        .unwrap_or_default();
    for r in audit_rows {
        let sev = if r.action.contains("fail") || r.action.contains("deny") {
            "warn"
        } else {
            "info"
        };
        items.push(DiagnosticEntry {
            id: format!("au:{}", r.id),
            created_at: r.created_at,
            source: "audit_logs".into(),
            severity: sev.into(),
            category: r.action.clone(),
            summary: format!("{} on {}", r.action, r.entity_type),
            detail: r
                .entity_id
                .as_deref()
                .map(|e| format!("entity_id={}", truncate(e, 16)))
                .unwrap_or_else(|| "—".into()),
            entity_type: Some(r.entity_type),
            entity_id: r.entity_id,
            request_id: r.request_id,
        });
    }

    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    items.truncate(limit as usize);

    Response::from_json(&DiagnosticsResponse {
        generated_at_ms: now,
        window_hours: hours,
        items,
        notes: vec![
            "Merged from license_events, activation_attempts, failed uploads, and audit_logs.",
            "Secrets, license keys, and private URLs are never included.",
            "Use Filter by severity/source when hunting a client bug.",
        ],
    })
}
