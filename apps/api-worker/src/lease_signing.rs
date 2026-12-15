//! Worker-side lease signing using a secret seed (never returned to clients).
//!
//! ## Threat model (Worker secrets)
//! - Private material lives only in the Worker secret `LEASE_SIGNING_SEED` (32-byte hex).
//! - Public key + key_id are stored in D1 `signing_key_metadata` for client discovery.
//! - Compromising a Worker deployment or the Cloudflare account can mint leases.
//! - Migration path: move signing to an isolated HSM/KMS or a dedicated signer service;
//!   keep the same Ed25519 + canonical-JSON format and rotate `key_id`.

use api_contracts::LeaseClaims;
use crypto_core::KeyPair;
use licensing_core::sign_lease;
use serde::Deserialize;
use worker::*;

use crate::secrets::allow_dev_secret_fallback;

const DEFAULT_SEED_HEX: &str = "0101010101010101010101010101010101010101010101010101010101010101";
const DEFAULT_KEY_ID: &str = "lease-signing-dev-1";

pub struct SignerContext {
    pub keypair: KeyPair,
    pub key_id: String,
}

pub fn load_signer(env: &Env) -> Result<SignerContext> {
    let raw = env
        .secret("LEASE_SIGNING_SEED")
        .ok()
        .map(|s| s.to_string())
        .or_else(|| env.var("LEASE_SIGNING_SEED").ok().map(|v| v.to_string()));

    let seed_hex = match raw {
        Some(v) if !v.trim().is_empty() && v.trim() != DEFAULT_SEED_HEX => v,
        Some(v) if v.trim() == DEFAULT_SEED_HEX && allow_dev_secret_fallback(env) => v,
        None if allow_dev_secret_fallback(env) => DEFAULT_SEED_HEX.to_string(),
        Some(_) => {
            return Err(Error::RustError(
                "LEASE_SIGNING_SEED must be set to a non-default 32-byte hex secret".into(),
            ));
        }
        None => {
            return Err(Error::RustError(
                "LEASE_SIGNING_SEED secret is required".into(),
            ));
        }
    };

    let key_id = env
        .var("LEASE_SIGNING_KEY_ID")
        .ok()
        .map(|v| v.to_string())
        .or_else(|| {
            env.secret("LEASE_SIGNING_KEY_ID")
                .ok()
                .map(|v| v.to_string())
        })
        .unwrap_or_else(|| {
            if allow_dev_secret_fallback(env) {
                DEFAULT_KEY_ID.to_string()
            } else {
                String::new()
            }
        });
    if key_id.is_empty() {
        return Err(Error::RustError(
            "LEASE_SIGNING_KEY_ID is required when dev secret fallback is disabled".into(),
        ));
    }

    let bytes = hex::decode(seed_hex.trim()).map_err(|e| Error::RustError(e.to_string()))?;
    if bytes.len() != 32 {
        return Err(Error::RustError(
            "LEASE_SIGNING_SEED must be 32 bytes hex".into(),
        ));
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&bytes);
    Ok(SignerContext {
        keypair: KeyPair::from_seed(seed),
        key_id,
    })
}

/// Ensure D1 public metadata matches the active Worker signing key.
pub async fn ensure_public_key_registered(db: &D1Database, signer: &SignerContext) -> Result<()> {
    let pk = signer.keypair.public_key_hex();
    let now = crate::timefmt::now_iso();

    #[derive(Deserialize)]
    struct Row {
        public_key: String,
        status: String,
    }
    let existing = db
        .prepare("SELECT public_key, status FROM signing_key_metadata WHERE key_id = ?1")
        .bind(&[signer.key_id.clone().into()])?
        .first::<Row>(None)
        .await?;

    match existing {
        Some(row) if row.public_key == pk && row.status == "active" => Ok(()),
        Some(_) => {
            db.prepare(
                "UPDATE signing_key_metadata SET public_key = ?1, status = 'active',
                    valid_from = ?2, retired_at = NULL WHERE key_id = ?3",
            )
            .bind(&[pk.into(), now.into(), signer.key_id.clone().into()])?
            .run()
            .await?;
            Ok(())
        }
        None => {
            let id = format!("sk-{}", signer.key_id);
            db.prepare(
                "INSERT INTO signing_key_metadata
                    (id, key_id, algorithm, public_key, status, valid_from, created_at)
                 VALUES (?1, ?2, 'Ed25519', ?3, 'active', ?4, ?4)",
            )
            .bind(&[
                id.into(),
                signer.key_id.clone().into(),
                pk.into(),
                now.into(),
            ])?
            .run()
            .await?;
            Ok(())
        }
    }
}

#[allow(clippy::too_many_arguments, dead_code)]
pub fn mint_lease(
    signer: &SignerContext,
    license_id: &str,
    activation_id: &str,
    product_code: &str,
    device_id: &str,
    issued_at: &str,
    expires_at: &str,
    updates_until: Option<String>,
) -> Result<api_contracts::SignedLease> {
    mint_lease_with_extras(
        signer,
        license_id,
        activation_id,
        product_code,
        device_id,
        issued_at,
        expires_at,
        &LeaseExtras {
            features: Vec::new(),
            updates_until,
            allowed_channels: vec!["stable".into()],
        },
    )
}

#[derive(Clone, Default)]
pub struct LeaseExtras {
    pub features: Vec<String>,
    pub updates_until: Option<String>,
    pub allowed_channels: Vec<String>,
}

pub async fn load_lease_extras(db: &D1Database, license_id: &str) -> Result<LeaseExtras> {
    let mut extras = LeaseExtras {
        allowed_channels: vec!["stable".into()],
        ..Default::default()
    };
    #[derive(Deserialize)]
    struct Feat {
        entitlement_code: String,
    }
    extras.features = db
        .prepare("SELECT entitlement_code FROM license_entitlements WHERE license_id = ?1")
        .bind(&[license_id.into()])?
        .all()
        .await?
        .results::<Feat>()
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.entitlement_code)
        .collect();
    #[derive(Deserialize)]
    struct Ue {
        ends_at: Option<String>,
        allowed_channels_json: Option<String>,
    }
    if let Some(ue) = db
        .prepare(
            "SELECT ends_at, allowed_channels_json FROM update_entitlements
             WHERE license_id = ?1 AND status = 'active'
             ORDER BY created_at DESC LIMIT 1",
        )
        .bind(&[license_id.into()])?
        .first::<Ue>(None)
        .await?
    {
        extras.updates_until = ue.ends_at;
        if let Some(raw) = ue.allowed_channels_json.as_deref() {
            if let Ok(ch) = serde_json::from_str::<Vec<String>>(raw) {
                if !ch.is_empty() {
                    extras.allowed_channels = ch;
                }
            }
        }
    }
    Ok(extras)
}

#[allow(clippy::too_many_arguments)]
pub fn mint_lease_with_extras(
    signer: &SignerContext,
    license_id: &str,
    activation_id: &str,
    product_code: &str,
    device_id: &str,
    issued_at: &str,
    expires_at: &str,
    extras: &LeaseExtras,
) -> Result<api_contracts::SignedLease> {
    let mut claims = LeaseClaims::new_v1(
        new_lease_id(),
        license_id,
        activation_id,
        product_code,
        device_id,
        issued_at,
        issued_at,
        expires_at,
        &signer.key_id,
    );
    claims.features = extras.features.clone();
    claims.updates_until = extras.updates_until.clone();
    claims.allowed_channels = extras.allowed_channels.clone();
    sign_lease(&signer.keypair, &signer.key_id, claims).map_err(|e| Error::RustError(e.to_string()))
}

fn new_lease_id() -> String {
    let mut buf = [0u8; 16];
    let _ = crypto_core::fill_random(&mut buf);
    hex::encode(buf)
}
