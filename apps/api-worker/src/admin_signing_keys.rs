//! Public signing-key registry (Phase 8). Private keys never leave Worker secrets.

use serde::{Deserialize, Serialize};
use worker::*;

use crate::admin_auth::require_permission;
use crate::lease_signing::{ensure_public_key_registered, load_signer};

#[derive(Deserialize, Serialize)]
struct KeyView {
    key_id: String,
    algorithm: String,
    public_key: String,
    status: String,
    valid_from: String,
    valid_until: Option<String>,
}

/// Unauthenticated client discovery of active lease verification keys.
pub async fn list_public_keys(_req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    // Ensure the currently configured Worker key is published.
    if let Ok(signer) = load_signer(&ctx.env) {
        let _ = ensure_public_key_registered(&db, &signer).await;
    }
    let rows = db
        .prepare(
            "SELECT key_id, algorithm, public_key, status, valid_from, valid_until
             FROM signing_key_metadata
             WHERE status IN ('active', 'retired')
             ORDER BY valid_from DESC",
        )
        .all()
        .await?
        .results::<KeyView>()?;
    #[derive(Serialize)]
    struct List {
        items: Vec<KeyView>,
    }
    Response::from_json(&List { items: rows })
}

pub async fn admin_list_keys(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "products.read").await {
        return Ok(res);
    }
    list_public_keys(req, ctx).await
}

pub async fn retire_key(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.write").await {
        return Ok(res);
    }
    let key_id = ctx.param("key_id").cloned().unwrap_or_default();
    let now = format!("{}", Date::now().as_millis());
    db.prepare(
        "UPDATE signing_key_metadata SET status = 'retired', retired_at = ?1, valid_until = ?1
         WHERE key_id = ?2 AND status = 'active'",
    )
    .bind(&[now.into(), key_id.clone().into()])?
    .run()
    .await?;
    #[derive(Serialize)]
    struct Out {
        key_id: String,
        status: &'static str,
    }
    Response::from_json(&Out {
        key_id,
        status: "retired",
    })
}

/// Publish / refresh the public key for the Worker’s current `LEASE_SIGNING_*` secret.
pub async fn publish_active_key(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let db = ctx.env.d1("DB")?;
    if let Err(res) = require_permission(&db, &req, &ctx.env, "licenses.write").await {
        return Ok(res);
    }
    let signer = load_signer(&ctx.env)?;
    ensure_public_key_registered(&db, &signer).await?;
    #[derive(Serialize)]
    struct Out {
        key_id: String,
        public_key: String,
        status: &'static str,
    }
    Response::from_json(&Out {
        key_id: signer.key_id,
        public_key: signer.keypair.public_key_hex(),
        status: "active",
    })
}
