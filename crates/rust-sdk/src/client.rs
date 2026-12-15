use api_contracts::{
    ActivateLicenseRequest, ActivateLicenseResponse, DeactivateLicenseRequest,
    DeactivateLicenseResponse, DeviceInfo, DownloadAuthorizeRequest, DownloadAuthorizeResponse,
    SignedLease, UpdateCheckRequest, UpdateCheckResponse, UpdateResultRequest,
    UpdateResultResponse, ValidateLicenseRequest, ValidateLicenseResponse,
};
use licensing_core::verify_lease;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::error::SdkError;
use crate::lease_store::LeaseStore;

const MAX_RETRIES: u32 = 4;
const OFFLINE_CLOCK_SKEW_MS: i64 = 60_000;

#[derive(Clone, Debug)]
pub struct ClientConfig {
    pub base_url: String,
    pub product_code: String,
    pub timeout: Duration,
    pub offline_grace_ms: i64,
}

impl ClientConfig {
    pub fn new(base_url: impl Into<String>, product_code: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            product_code: product_code.into(),
            timeout: Duration::from_secs(15),
            offline_grace_ms: 0,
        }
    }
}

pub struct SoftmanagerClient {
    cfg: ClientConfig,
    http: Client,
    device: DeviceInfo,
    store: Arc<dyn LeaseStore>,
    public_keys: HashMap<String, String>,
}

impl SoftmanagerClient {
    pub fn new(
        cfg: ClientConfig,
        device: DeviceInfo,
        store: Arc<dyn LeaseStore>,
    ) -> Result<Self, SdkError> {
        let http = Client::builder()
            .timeout(cfg.timeout)
            .build()
            .map_err(SdkError::Http)?;
        Ok(Self {
            cfg,
            http,
            device,
            store,
            public_keys: HashMap::new(),
        })
    }

    pub fn cached_lease(&self) -> Result<Option<SignedLease>, SdkError> {
        self.store.load()
    }

    pub async fn refresh_public_keys(&mut self) -> Result<(), SdkError> {
        #[derive(Deserialize)]
        struct KeyRow {
            key_id: String,
            public_key: String,
            status: String,
        }
        #[derive(Deserialize)]
        struct List {
            items: Vec<KeyRow>,
        }
        let url = format!("{}/api/v1/keys/lease", self.cfg.base_url);
        let list: List = self.get_json_retry(&url).await?;
        self.public_keys.clear();
        for k in list.items {
            if k.status == "active" || k.status == "retired" {
                self.public_keys.insert(k.key_id, k.public_key);
            }
        }
        Ok(())
    }

    pub async fn activate(
        &mut self,
        license_key: &str,
        email: &str,
    ) -> Result<ActivateLicenseResponse, SdkError> {
        let url = format!("{}/api/v1/licenses/activate", self.cfg.base_url);
        let email = email.trim();
        let body = ActivateLicenseRequest {
            product_code: domain::ProductCode(self.cfg.product_code.clone()),
            license_key: license_key.into(),
            device: self.device.clone(),
            email: (!email.is_empty()).then(|| email.to_ascii_lowercase()),
            application_version: None,
            sdk_version: Some(env!("CARGO_PKG_VERSION").into()),
            user_id: None,
        };
        let res: ActivateLicenseResponse = self.post_json_retry(&url, &body).await?;
        self.store.save(&res.lease)?;
        Ok(res)
    }

    pub async fn validate_online(&mut self) -> Result<ValidateLicenseResponse, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let url = format!("{}/api/v1/licenses/validate", self.cfg.base_url);
        let body = ValidateLicenseRequest {
            activation_id: lease.claims.activation_id.clone(),
            lease_id: Some(lease.claims.lease_id.clone()),
            application_version: None,
            sdk_version: Some(env!("CARGO_PKG_VERSION").into()),
            user_id: None,
        };
        let res: ValidateLicenseResponse = self.post_json_retry(&url, &body).await?;
        self.store.save(&res.lease)?;
        Ok(res)
    }

    pub async fn deactivate(&mut self) -> Result<DeactivateLicenseResponse, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let url = format!("{}/api/v1/licenses/deactivate", self.cfg.base_url);
        let body = DeactivateLicenseRequest {
            activation_id: lease.claims.activation_id.clone(),
            reason: Some("client".into()),
        };
        let res: DeactivateLicenseResponse = self.post_json_retry(&url, &body).await?;
        self.store.clear()?;
        Ok(res)
    }

    pub async fn check_update(
        &self,
        current_version: &str,
        platform: &str,
        architecture: &str,
        channel: &str,
    ) -> Result<UpdateCheckResponse, SdkError> {
        self.check_update_hashed(current_version, platform, architecture, channel, None)
            .await
    }

    pub async fn check_update_hashed(
        &self,
        current_version: &str,
        platform: &str,
        architecture: &str,
        channel: &str,
        installed_artifact_hash: Option<&str>,
    ) -> Result<UpdateCheckResponse, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let url = format!("{}/api/v1/updates/check", self.cfg.base_url);
        let body = UpdateCheckRequest {
            product_code: domain::ProductCode(self.cfg.product_code.clone()),
            activation_id: lease.claims.activation_id.clone(),
            current_version: current_version.into(),
            platform: platform.into(),
            architecture: architecture.into(),
            channel: channel.into(),
            installed_artifact_hash: installed_artifact_hash.map(|s| s.to_string()),
            sdk_version: Some(env!("CARGO_PKG_VERSION").into()),
        };
        let res: UpdateCheckResponse = self.post_json_retry(&url, &body).await?;
        if res.mandatory == Some(true) && res.update_available {
            // Callers must apply this release; skipping is a policy violation.
        }
        Ok(res)
    }

    pub async fn report_update_result(
        &self,
        release_id: &str,
        result: &str,
        from_version: Option<&str>,
        to_version: Option<&str>,
        error_code: Option<&str>,
    ) -> Result<UpdateResultResponse, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let url = format!("{}/api/v1/client/update-result", self.cfg.base_url);
        let body = UpdateResultRequest {
            activation_id: lease.claims.activation_id.clone(),
            release_id: release_id.into(),
            result: result.into(),
            from_version: from_version.map(|s| s.to_string()),
            to_version: to_version.map(|s| s.to_string()),
            error_code: error_code.map(|s| s.to_string()),
        };
        self.post_json_retry(&url, &body).await
    }

    pub async fn authorize_download(
        &self,
        release_file_id: &str,
    ) -> Result<DownloadAuthorizeResponse, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let url = format!("{}/api/v1/updates/download-authorize", self.cfg.base_url);
        let body = DownloadAuthorizeRequest {
            activation_id: lease.claims.activation_id.clone(),
            release_file_id: release_file_id.into(),
        };
        self.post_json_retry(&url, &body).await
    }

    /// Offline check: signature + product/device binding + expiry (with optional grace).
    pub fn validate_offline(&self, now_ms: i64) -> Result<SignedLease, SdkError> {
        let lease = self.store.load()?.ok_or(SdkError::OfflineUnavailable)?;
        let pk = self
            .public_keys
            .get(&lease.claims.signing_key_id)
            .ok_or(SdkError::Config(format!(
                "unknown signing key {}",
                lease.claims.signing_key_id
            )))?;
        let not_before = licensing_core::parse_instant_ms(&lease.claims.not_before).unwrap_or(0);
        let expires =
            licensing_core::parse_instant_ms(&lease.claims.expires_at).unwrap_or(i64::MAX);
        if now_ms + OFFLINE_CLOCK_SKEW_MS < not_before {
            return Err(SdkError::Lease(licensing_core::LeaseError::NotBefore));
        }
        if now_ms > expires.saturating_add(self.cfg.offline_grace_ms) {
            return Err(SdkError::Lease(licensing_core::LeaseError::Expired));
        }
        // Probe a timestamp inside the signed validity window so signature checks
        // succeed even when the client is in the offline grace window past expires_at.
        let probe = now_ms.clamp(not_before, expires);
        verify_lease(
            &lease,
            pk,
            probe,
            Some(&self.device.device_id),
            Some(&self.cfg.product_code),
        )?;
        Ok(lease)
    }

    async fn post_json_retry<B: serde::Serialize, T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
        body: &B,
    ) -> Result<T, SdkError> {
        let mut attempt = 0u32;
        loop {
            let res = self.http.post(url).json(body).send().await;
            match res {
                Ok(resp) => {
                    let status = resp.status();
                    let text = resp.text().await.unwrap_or_default();
                    if status.is_success() {
                        return serde_json::from_str(&text).map_err(|e| SdkError::Api {
                            status: status.as_u16(),
                            body: format!("decode: {e}; body={text}"),
                        });
                    }
                    if status.as_u16() == 429 || status.is_server_error() {
                        attempt += 1;
                        if attempt > MAX_RETRIES {
                            return Err(SdkError::RetriesExhausted);
                        }
                        sleep_backoff(attempt).await;
                        continue;
                    }
                    return Err(SdkError::Api {
                        status: status.as_u16(),
                        body: text,
                    });
                }
                Err(e) if e.is_timeout() || e.is_connect() => {
                    attempt += 1;
                    if attempt > MAX_RETRIES {
                        return Err(SdkError::RetriesExhausted);
                    }
                    sleep_backoff(attempt).await;
                }
                Err(e) => return Err(SdkError::Http(e)),
            }
        }
    }

    async fn get_json_retry<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
    ) -> Result<T, SdkError> {
        let mut attempt = 0u32;
        loop {
            match self.http.get(url).send().await {
                Ok(resp) => {
                    let status = resp.status();
                    let text = resp.text().await.unwrap_or_default();
                    if status.is_success() {
                        return serde_json::from_str(&text).map_err(|e| SdkError::Api {
                            status: status.as_u16(),
                            body: format!("decode: {e}; body={text}"),
                        });
                    }
                    if status.as_u16() == 429 || status.is_server_error() {
                        attempt += 1;
                        if attempt > MAX_RETRIES {
                            return Err(SdkError::RetriesExhausted);
                        }
                        sleep_backoff(attempt).await;
                        continue;
                    }
                    return Err(SdkError::Api {
                        status: status.as_u16(),
                        body: text,
                    });
                }
                Err(e) if e.is_timeout() || e.is_connect() => {
                    attempt += 1;
                    if attempt > MAX_RETRIES {
                        return Err(SdkError::RetriesExhausted);
                    }
                    sleep_backoff(attempt).await;
                }
                Err(e) => return Err(SdkError::Http(e)),
            }
        }
    }
}

async fn sleep_backoff(attempt: u32) {
    let base_ms = 100u64 << attempt.min(5);
    let jitter = (attempt as u64 * 17) % 50;
    tokio::time::sleep(Duration::from_millis(base_ms + jitter)).await;
}
