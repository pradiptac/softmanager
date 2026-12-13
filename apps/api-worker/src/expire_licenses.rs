//! Expire licenses whose usage window (plus grace) has passed.

use licensing_core::{apply_transition, parse_instant_ms, LicenseStatus, LicenseTransition};
use serde::Deserialize;
use worker::*;

use crate::timefmt::{now_iso, now_ms};

#[derive(Deserialize)]
struct Row {
    id: String,
    status: String,
    expires_at: Option<String>,
    grace_days: Option<f64>,
}

pub async fn run(env: &Env) -> Result<u32> {
    let db = env.d1("DB")?;
    expire_in_db(&db).await
}

pub async fn expire_in_db(db: &D1Database) -> Result<u32> {
    let now = now_ms();
    let rows = db
        .prepare(
            "SELECT id, status, expires_at, grace_days FROM licenses
             WHERE status IN ('active', 'renewed') AND expires_at IS NOT NULL AND expires_at != ''",
        )
        .all()
        .await?
        .results::<Row>()?;
    let mut n = 0u32;
    let stamp = now_iso();
    for row in rows {
        let Some(exp) = row.expires_at.as_deref().and_then(parse_instant_ms) else {
            continue;
        };
        let grace_ms = (row.grace_days.unwrap_or(0.0) as i64).saturating_mul(24 * 60 * 60 * 1000);
        if now < exp.saturating_add(grace_ms) {
            continue;
        }
        let Some(from) = LicenseStatus::parse(&row.status) else {
            continue;
        };
        if apply_transition(from, LicenseTransition::Expire).is_err() {
            continue;
        }
        db.prepare("UPDATE licenses SET status = 'expired', updated_at = ?1 WHERE id = ?2")
            .bind(&[stamp.clone().into(), row.id.into()])?
            .run()
            .await?;
        n += 1;
    }
    Ok(n)
}
