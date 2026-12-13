//! Admin activation listing and forced deactivation (Phase 7).

use auth_core::new_session_token;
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

#[derive(Deserialize, Serialize)]
pub struct ActivationView {
    pub id: String,
    pub license_id: String,
    pub product_id: String,
    pub device_id: String,
    pub device_name: Option<String>,
    pub os: Option<String>,
    pub status: String,
    pub activated_at: String,
    pub last_validated_at: Option<String>,
    pub deactivated_at: Option<String>,
}

pub async fn list_activations(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.read").await {
        return Ok(res);
    }
    let url = req.url()?;
    let license_id = url
        .query_pairs()
        .find(|(k, _)| k == "license_id")
        .map(|(_, v)| v.to_string())
        .unwrap_or_default();
    let limit = url
        .query_pairs()
        .find(|(k, _)| k == "limit")
        .and_then(|(_, v)| v.parse::<f64>().ok())
        .unwrap_or(50.0)
        .min(200.0);

    let rows = if license_id.is_empty() {
        db.prepare(
            "SELECT id, license_id, product_id, device_id, device_name, os, status,
                    activated_at, last_validated_at, deactivated_at
             FROM license_activations
             ORDER BY activated_at DESC LIMIT ?1",
        )
        .bind(&[limit.into()])?
        .all()
        .await?
        .results::<ActivationView>()?
    } else {
        db.prepare(
            "SELECT id, license_id, product_id, device_id, device_name, os, status,
                    activated_at, last_validated_at, deactivated_at
             FROM license_activations
             WHERE license_id = ?1
             ORDER BY activated_at DESC LIMIT ?2",
        )
        .bind(&[license_id.into(), limit.into()])?
        .all()
        .await?
        .results::<ActivationView>()?
    };

    #[derive(Serialize)]
    struct List {
        items: Vec<ActivationView>,
    }
    Response::from_json(&List { items: rows })
}

pub async fn admin_deactivate(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    #[derive(Deserialize)]
    struct Row {
        id: String,
        license_id: String,
        status: String,
    }
    let row = db
        .prepare("SELECT id, license_id, status FROM license_activations WHERE id = ?1")
        .bind(&[id.into()])?
        .first::<Row>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    let now = now_iso();
    if row.status == "active" {
        db.prepare(
            "UPDATE license_activations SET status = 'deactivated', deactivated_at = ?1, updated_at = ?1
             WHERE id = ?2",
        )
        .bind(&[now.clone().into(), row.id.clone().into()])?
        .run()
        .await?;
    }
    db.prepare(
        "INSERT INTO license_events (id, license_id, activation_id, event_type, event_result, created_at)
         VALUES (?1, ?2, ?3, 'deactivation.admin', 'admin', ?4)",
    )
    .bind(&[
        new_id().into(),
        row.license_id.into(),
        row.id.clone().into(),
        now.into(),
    ])?
    .run()
    .await?;
    let _ = db
        .prepare(
            "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
             VALUES (?1, ?2, 'activation.deactivate', 'activation', ?3, ?4)",
        )
        .bind(&[
            new_id().into(),
            session.admin_user_id.into(),
            row.id.clone().into(),
            now_iso().into(),
        ])?
        .run()
        .await;

    #[derive(Serialize)]
    struct Out {
        id: String,
        status: &'static str,
    }
    Response::from_json(&Out {
        id: row.id,
        status: "deactivated",
    })
}

#[derive(Deserialize)]
struct TransferDeviceBody {
    #[serde(default)]
    reactivate: Option<bool>,
}

pub async fn transfer_device(mut req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    let session = match require_permission(&db, &req, &ctx.env, "licenses.write").await {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    let id = ctx.param("id").cloned().unwrap_or_default();
    let body: TransferDeviceBody = req
        .json()
        .await
        .unwrap_or(TransferDeviceBody { reactivate: None });
    #[derive(Deserialize)]
    struct Row {
        id: String,
        license_id: String,
        product_id: String,
        device_id: String,
        device_fingerprint_hash: String,
        #[allow(dead_code)]
        status: String,
    }
    let row = db
        .prepare(
            "SELECT id, license_id, product_id, device_id, device_fingerprint_hash, status
             FROM license_activations WHERE id = ?1",
        )
        .bind(&[id.into()])?
        .first::<Row>(None)
        .await?;
    let Some(row) = row else {
        return Response::error("not found", 404);
    };
    let now = now_iso();
    db.prepare(
        "UPDATE license_activations SET status = 'superseded', deactivated_at = ?1, updated_at = ?1
         WHERE id = ?2",
    )
    .bind(&[now.clone().into(), row.id.clone().into()])?
    .run()
    .await?;
    let mut new_id_out: Option<String> = None;
    if body.reactivate.unwrap_or(false) {
        let nid = new_id();
        db.prepare(
            "INSERT INTO license_activations (
                id, license_id, product_id, device_id, device_fingerprint_hash,
                status, activated_at, last_validated_at, created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,'active',?6,?6,?6,?6)",
        )
        .bind(&[
            nid.clone().into(),
            row.license_id.clone().into(),
            row.product_id.into(),
            row.device_id.into(),
            row.device_fingerprint_hash.into(),
            now.clone().into(),
        ])?
        .run()
        .await?;
        new_id_out = Some(nid);
    }
    let _ = db
        .prepare(
            "INSERT INTO license_events (id, license_id, activation_id, event_type, event_result, created_at)
             VALUES (?1,?2,?3,'activation.transfer','superseded',?4)",
        )
        .bind(&[
            new_id().into(),
            row.license_id.into(),
            row.id.clone().into(),
            now.clone().into(),
        ])?
        .run()
        .await;
    let _ = db
        .prepare(
            "INSERT INTO audit_logs (id, admin_user_id, action, entity_type, entity_id, created_at)
             VALUES (?1,?2,'activation.transfer','activation',?3,?4)",
        )
        .bind(&[
            new_id().into(),
            session.admin_user_id.into(),
            row.id.clone().into(),
            now.into(),
        ])?
        .run()
        .await;
    Response::from_json(&serde_json::json!({
        "id": row.id,
        "status": "superseded",
        "reactivated_id": new_id_out,
    }))
}
