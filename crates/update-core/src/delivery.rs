//! Update eligibility and download authorization rules (binding-free).

use thiserror::Error;

use crate::release::{client_visible, ReleaseStatus};

pub const DEFAULT_DOWNLOAD_TTL_SECS: u64 = 300;
pub const MAX_DOWNLOAD_PROXY_BYTES: u64 = 100 * 1024 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeliveryError {
    #[error("activation not authorized")]
    UnauthorizedActivation,
    #[error("license not valid for updates")]
    LicenseInvalid,
    #[error("update entitlement missing or expired")]
    UpdatesNotEntitled,
    #[error("channel not allowed")]
    ChannelDenied,
    #[error("no eligible release")]
    NoEligibleRelease,
    #[error("release not available")]
    ReleaseUnavailable,
    #[error("release file not found")]
    FileNotFound,
    #[error("download token expired or invalid")]
    TokenInvalid,
    #[error("object key must be server-resolved")]
    ArbitraryKeyRejected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidateRelease {
    pub release_id: String,
    pub version: String,
    pub status: ReleaseStatus,
    pub platform: String,
    pub architecture: String,
    pub channel_code: String,
    pub requires_update_entitlement: bool,
    pub rollout_percentage: i32,
    pub mandatory: bool,
    pub minimum_supported_version: Option<String>,
    pub channel_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EligibilityInput<'a> {
    pub activation_active: bool,
    pub license_allows_usage: bool,
    pub updates_allowed: bool,
    pub allowed_channels: &'a [String],
    pub product_matches: bool,
    pub requested_platform: &'a str,
    pub requested_architecture: &'a str,
    pub requested_channel: &'a str,
    pub current_version: &'a str,
    pub activation_id: &'a str,
}

/// Lexicographic semver-ish compare: split on `.` / `-`, compare numeric parts numerically.
pub fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = version_parts(a);
    let pb = version_parts(b);
    let n = pa.len().max(pb.len());
    for i in 0..n {
        let x = pa.get(i).copied().unwrap_or(0);
        let y = pb.get(i).copied().unwrap_or(0);
        match x.cmp(&y) {
            std::cmp::Ordering::Equal => {}
            other => return other,
        }
    }
    a.cmp(b)
}

fn version_parts(v: &str) -> Vec<u64> {
    v.split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse().ok())
        .collect()
}

/// Stable 0..=99 bucket from activation id (SHA-256 first byte).
pub fn rollout_bucket(activation_id: &str) -> u32 {
    use sha2::{Digest, Sha256};
    let dig = Sha256::digest(activation_id.as_bytes());
    u32::from(dig[0]) % 100
}

pub fn in_rollout(activation_id: &str, percentage: i32) -> bool {
    if percentage >= 100 {
        return true;
    }
    if percentage <= 0 {
        return false;
    }
    rollout_bucket(activation_id) < percentage as u32
}

pub fn channel_allowed(allowed: &[String], channel: &str) -> bool {
    let ch = channel.trim().to_ascii_lowercase();
    allowed.iter().any(|c| c.trim().eq_ignore_ascii_case(&ch))
}

/// Filter + pick the newest eligible release, or an error explaining denial.
pub fn select_release(
    input: &EligibilityInput<'_>,
    candidates: &[CandidateRelease],
) -> Result<CandidateRelease, DeliveryError> {
    if !input.activation_active {
        return Err(DeliveryError::UnauthorizedActivation);
    }
    if !input.license_allows_usage {
        return Err(DeliveryError::LicenseInvalid);
    }
    if !input.product_matches {
        return Err(DeliveryError::NoEligibleRelease);
    }
    if input.allowed_channels.is_empty() {
        return Err(DeliveryError::ChannelDenied);
    }

    let effective_channel = if input.allowed_channels.len() == 1 {
        input.allowed_channels[0].as_str()
    } else {
        input.requested_channel
    };
    if !channel_allowed(input.allowed_channels, effective_channel) {
        return Err(DeliveryError::ChannelDenied);
    }

    let mut blocked_for_entitlement = false;
    let mut pool: Vec<&CandidateRelease> = Vec::new();
    for c in candidates {
        if !client_visible(c.status) {
            continue;
        }
        if !c.channel_active {
            continue;
        }
        if !c.platform.eq_ignore_ascii_case(input.requested_platform) {
            continue;
        }
        if !c
            .architecture
            .eq_ignore_ascii_case(input.requested_architecture)
        {
            continue;
        }
        if !c.channel_code.eq_ignore_ascii_case(effective_channel) {
            continue;
        }
        if !in_rollout(input.activation_id, c.rollout_percentage) {
            continue;
        }
        if c.requires_update_entitlement && !input.updates_allowed {
            blocked_for_entitlement = true;
            continue;
        }
        pool.push(c);
    }

    if pool.is_empty() {
        if blocked_for_entitlement {
            return Err(DeliveryError::UpdatesNotEntitled);
        }
        return Err(DeliveryError::NoEligibleRelease);
    }

    fn newer(a: &CandidateRelease, b: &CandidateRelease) -> bool {
        compare_versions(&a.version, &b.version) == std::cmp::Ordering::Greater
    }

    let below_floor = |c: &CandidateRelease| {
        c.minimum_supported_version
            .as_deref()
            .map(|min| compare_versions(input.current_version, min) == std::cmp::Ordering::Less)
            .unwrap_or(false)
    };

    let mut forced: Option<&CandidateRelease> = None;
    for c in &pool {
        if c.mandatory
            && compare_versions(&c.version, input.current_version) == std::cmp::Ordering::Greater
            || below_floor(c)
        {
            match forced {
                None => forced = Some(*c),
                Some(b) if newer(c, b) => forced = Some(*c),
                _ => {}
            }
        }
    }
    if let Some(c) = forced {
        return Ok(c.clone());
    }

    let mut best: Option<&CandidateRelease> = None;
    for c in &pool {
        if compare_versions(&c.version, input.current_version) != std::cmp::Ordering::Greater {
            continue;
        }
        match best {
            None => best = Some(*c),
            Some(b) if newer(c, b) => best = Some(*c),
            _ => {}
        }
    }

    best.cloned().ok_or(DeliveryError::NoEligibleRelease)
}

/// Re-check before minting a download URL for a known published file.
pub fn assert_download_allowed(
    input: &EligibilityInput<'_>,
    release: &CandidateRelease,
    file_belongs_to_release: bool,
) -> Result<(), DeliveryError> {
    if !input.activation_active {
        return Err(DeliveryError::UnauthorizedActivation);
    }
    if !input.license_allows_usage {
        return Err(DeliveryError::LicenseInvalid);
    }
    if !input.product_matches {
        return Err(DeliveryError::ReleaseUnavailable);
    }
    if !channel_allowed(input.allowed_channels, &release.channel_code) {
        return Err(DeliveryError::ChannelDenied);
    }
    if !client_visible(release.status) {
        return Err(DeliveryError::ReleaseUnavailable);
    }
    if release.requires_update_entitlement && !input.updates_allowed {
        return Err(DeliveryError::UpdatesNotEntitled);
    }
    if !in_rollout(input.activation_id, release.rollout_percentage) {
        return Err(DeliveryError::ReleaseUnavailable);
    }
    if !file_belongs_to_release {
        return Err(DeliveryError::FileNotFound);
    }
    Ok(())
}

pub fn assert_not_arbitrary_key(
    client_supplied_object_key: Option<&str>,
) -> Result<(), DeliveryError> {
    if client_supplied_object_key
        .map(|s| !s.is_empty())
        .unwrap_or(false)
    {
        return Err(DeliveryError::ArbitraryKeyRejected);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_input<'a>(
        channels: &'a [String],
        activation_id: &'a str,
        current: &'a str,
    ) -> EligibilityInput<'a> {
        EligibilityInput {
            activation_active: true,
            license_allows_usage: true,
            updates_allowed: true,
            allowed_channels: channels,
            product_matches: true,
            requested_platform: "windows",
            requested_architecture: "x86_64",
            requested_channel: "stable",
            current_version: current,
            activation_id,
        }
    }

    fn cand(version: &str, pct: i32) -> CandidateRelease {
        CandidateRelease {
            release_id: format!("r-{version}"),
            version: version.into(),
            status: ReleaseStatus::Published,
            platform: "windows".into(),
            architecture: "x86_64".into(),
            channel_code: "stable".into(),
            requires_update_entitlement: true,
            rollout_percentage: pct,
            mandatory: false,
            minimum_supported_version: None,
            channel_active: true,
        }
    }

    #[test]
    fn version_ordering() {
        assert_eq!(
            compare_versions("1.2.0", "1.10.0"),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_versions("2.0.0", "1.9.9"),
            std::cmp::Ordering::Greater
        );
    }

    #[test]
    fn picks_newest_eligible() {
        let ch = vec!["stable".into()];
        let input = base_input(&ch, "act-1", "1.0.0");
        let got = select_release(&input, &[cand("1.1.0", 100), cand("1.2.0", 100)]).unwrap();
        assert_eq!(got.version, "1.2.0");
    }

    #[test]
    fn wrong_platform_filtered() {
        let ch = vec!["stable".into()];
        let input = base_input(&ch, "act-1", "1.0.0");
        let mut c = cand("2.0.0", 100);
        c.platform = "linux".into();
        assert_eq!(
            select_release(&input, &[c]).unwrap_err(),
            DeliveryError::NoEligibleRelease
        );
    }

    #[test]
    fn wrong_channel_denied() {
        let ch = vec!["stable".into(), "beta".into()];
        let mut input = base_input(&ch, "act-1", "1.0.0");
        input.requested_channel = "nightly";
        assert_eq!(
            select_release(&input, &[cand("2.0.0", 100)]).unwrap_err(),
            DeliveryError::ChannelDenied
        );
    }

    #[test]
    fn expired_updates_block_when_required() {
        let ch = vec!["stable".into()];
        let mut input = base_input(&ch, "act-1", "1.0.0");
        input.updates_allowed = false;
        assert_eq!(
            select_release(&input, &[cand("2.0.0", 100)]).unwrap_err(),
            DeliveryError::UpdatesNotEntitled
        );
    }

    #[test]
    fn pin_single_channel_ignores_request() {
        let ch = vec!["beta".into()];
        let mut input = base_input(&ch, "act-1", "1.0.0");
        input.requested_channel = "stable";
        let mut c = cand("2.0.0", 100);
        c.channel_code = "beta".into();
        let got = select_release(&input, &[c]).unwrap();
        assert_eq!(got.channel_code, "beta");
    }

    #[test]
    fn frozen_channel_skipped() {
        let ch = vec!["stable".into()];
        let input = base_input(&ch, "act-1", "1.0.0");
        let mut c = cand("2.0.0", 100);
        c.channel_active = false;
        assert_eq!(
            select_release(&input, &[c]).unwrap_err(),
            DeliveryError::NoEligibleRelease
        );
    }

    #[test]
    fn mandatory_selected_when_newer() {
        let ch = vec!["stable".into()];
        let input = base_input(&ch, "act-1", "1.0.0");
        let mut c = cand("1.5.0", 100);
        c.mandatory = true;
        let got = select_release(&input, &[c]).unwrap();
        assert_eq!(got.version, "1.5.0");
    }

    #[test]
    fn disabled_release_not_selected() {
        let ch = vec!["stable".into()];
        let input = base_input(&ch, "act-1", "1.0.0");
        let mut c = cand("2.0.0", 100);
        c.status = ReleaseStatus::Yanked;
        assert_eq!(
            select_release(&input, &[c]).unwrap_err(),
            DeliveryError::NoEligibleRelease
        );
    }

    #[test]
    fn unauthorized_activation() {
        let ch = vec!["stable".into()];
        let mut input = base_input(&ch, "act-1", "1.0.0");
        input.activation_active = false;
        assert_eq!(
            select_release(&input, &[cand("2.0.0", 100)]).unwrap_err(),
            DeliveryError::UnauthorizedActivation
        );
    }

    #[test]
    fn expired_license() {
        let ch = vec!["stable".into()];
        let mut input = base_input(&ch, "act-1", "1.0.0");
        input.license_allows_usage = false;
        assert_eq!(
            select_release(&input, &[cand("2.0.0", 100)]).unwrap_err(),
            DeliveryError::LicenseInvalid
        );
    }

    #[test]
    fn download_rejects_arbitrary_keys() {
        assert!(assert_not_arbitrary_key(None).is_ok());
        assert_eq!(
            assert_not_arbitrary_key(Some("artifacts/evil.bin")).unwrap_err(),
            DeliveryError::ArbitraryKeyRejected
        );
    }

    #[test]
    fn rollout_bucket_stable() {
        let b = rollout_bucket("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee");
        assert!(b < 100);
        assert_eq!(b, rollout_bucket("aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee"));
        assert!(!in_rollout("act", 0));
        assert!(in_rollout("act", 100));
    }
}
