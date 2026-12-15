//! Host-driven license/update maintenance tick.
//!
//! Softmanager does not run a background daemon inside the SDK. Call
//! [`SoftmanagerClient::maintenance_tick`] on app launch and on a timer
//! (e.g. every hour). The helper decides whether to validate online,
//! fall back offline, and optionally check for updates.

use api_contracts::UpdateCheckResponse;
use licensing_core::parse_instant_ms;

use crate::client::SoftmanagerClient;
use crate::error::SdkError;

/// Defaults tuned for desktop apps: validate about twice per lease day,
/// check updates once per day (plus launch).
#[derive(Debug, Clone)]
pub struct MaintenancePolicy {
    /// Minimum gap between online validations when the server does not
    /// return `next_validation_after` (default 12h).
    pub validate_interval_ms: i64,
    /// Minimum gap between update checks (default 24h).
    pub update_check_interval_ms: i64,
    /// When true, run an update check if due.
    pub check_updates: bool,
    pub current_version: String,
    pub platform: String,
    pub architecture: String,
    pub channel: String,
}

impl MaintenancePolicy {
    pub fn new(
        current_version: impl Into<String>,
        platform: impl Into<String>,
        architecture: impl Into<String>,
    ) -> Self {
        Self {
            validate_interval_ms: 12 * 60 * 60 * 1000,
            update_check_interval_ms: 24 * 60 * 60 * 1000,
            check_updates: true,
            current_version: current_version.into(),
            platform: platform.into(),
            architecture: architecture.into(),
            channel: "stable".into(),
        }
    }

    pub fn channel(mut self, channel: impl Into<String>) -> Self {
        self.channel = channel.into();
        self
    }

    pub fn without_update_checks(mut self) -> Self {
        self.check_updates = false;
        self
    }
}

/// Persist this alongside the lease store so intervals survive restarts.
#[derive(Debug, Clone, Default)]
pub struct MaintenanceState {
    pub last_online_validate_ms: Option<i64>,
    pub last_update_check_ms: Option<i64>,
    /// Server hint from activate/validate (`next_validation_after`).
    pub next_validation_after_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LicenseCheckKind {
    Online,
    Offline,
    SkippedFresh,
}

#[derive(Debug, Clone)]
pub struct MaintenanceReport {
    pub license: LicenseCheckKind,
    pub update: Option<UpdateCheckResponse>,
    pub state: MaintenanceState,
}

/// Pure scheduling helpers (unit-tested without HTTP).
pub fn validation_due(state: &MaintenanceState, now_ms: i64, policy: &MaintenancePolicy) -> bool {
    if let Some(next) = state.next_validation_after_ms {
        return now_ms >= next;
    }
    match state.last_online_validate_ms {
        None => true,
        Some(last) => now_ms.saturating_sub(last) >= policy.validate_interval_ms,
    }
}

pub fn update_check_due(state: &MaintenanceState, now_ms: i64, policy: &MaintenancePolicy) -> bool {
    if !policy.check_updates {
        return false;
    }
    match state.last_update_check_ms {
        None => true,
        Some(last) => now_ms.saturating_sub(last) >= policy.update_check_interval_ms,
    }
}

pub fn parse_server_instant(raw: Option<&str>) -> Option<i64> {
    raw.and_then(parse_instant_ms)
}

impl SoftmanagerClient {
    /// One maintenance tick: validate if due, then check updates if due.
    ///
    /// On online validation failure, falls back to offline lease verify so the
    /// app can keep running within grace while the network is down.
    pub async fn maintenance_tick(
        &mut self,
        now_ms: i64,
        policy: &MaintenancePolicy,
        mut state: MaintenanceState,
    ) -> Result<MaintenanceReport, SdkError> {
        let license = if validation_due(&state, now_ms, policy) {
            match self.validate_online().await {
                Ok(res) => {
                    state.last_online_validate_ms = Some(now_ms);
                    state.next_validation_after_ms =
                        parse_server_instant(res.next_validation_after.as_deref());
                    LicenseCheckKind::Online
                }
                Err(_) => {
                    // Network / server failure — still enforce offline lease.
                    let _ = self.validate_offline(now_ms)?;
                    LicenseCheckKind::Offline
                }
            }
        } else {
            // Even when online validate is not due, confirm the cached lease.
            let _ = self.validate_offline(now_ms)?;
            LicenseCheckKind::SkippedFresh
        };

        let mut update = None;
        if update_check_due(&state, now_ms, policy) {
            // Best-effort: license health already checked; update probe must not
            // take the app offline if the update endpoint is unreachable.
            if let Ok(res) = self
                .check_update(
                    &policy.current_version,
                    &policy.platform,
                    &policy.architecture,
                    &policy.channel,
                )
                .await
            {
                state.last_update_check_ms = Some(now_ms);
                update = Some(res);
            }
        }

        Ok(MaintenanceReport {
            license,
            update,
            state,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_due_without_hint_uses_interval() {
        let policy = MaintenancePolicy::new("1.0.0", "windows", "x86_64");
        let mut state = MaintenanceState::default();
        assert!(validation_due(&state, 1_000, &policy));
        state.last_online_validate_ms = Some(1_000);
        assert!(!validation_due(&state, 1_000 + 60_000, &policy));
        assert!(validation_due(
            &state,
            1_000 + policy.validate_interval_ms,
            &policy
        ));
    }

    #[test]
    fn validation_due_respects_server_hint() {
        let policy = MaintenancePolicy::new("1.0.0", "windows", "x86_64");
        let state = MaintenanceState {
            last_online_validate_ms: Some(0),
            next_validation_after_ms: Some(5_000),
            ..Default::default()
        };
        assert!(!validation_due(&state, 4_999, &policy));
        assert!(validation_due(&state, 5_000, &policy));
    }

    #[test]
    fn update_check_can_be_disabled() {
        let policy = MaintenancePolicy::new("1.0.0", "linux", "x86_64").without_update_checks();
        let state = MaintenanceState::default();
        assert!(!update_check_due(&state, 1, &policy));
    }
}
