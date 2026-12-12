use serde::{Deserialize, Serialize};

pub const ISSUE_KEY_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseType {
    Perpetual,
    Subscription,
    Trial,
    LifetimeUsageExpiringUpdates,
    DeviceLimited,
    UserLimited,
    Concurrent,
}

impl LicenseType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Perpetual => "perpetual",
            Self::Subscription => "subscription",
            Self::Trial => "trial",
            Self::LifetimeUsageExpiringUpdates => "lifetime_usage_expiring_updates",
            Self::DeviceLimited => "device_limited",
            Self::UserLimited => "user_limited",
            Self::Concurrent => "concurrent",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "perpetual" => Some(Self::Perpetual),
            "subscription" => Some(Self::Subscription),
            "trial" => Some(Self::Trial),
            "lifetime_usage_expiring_updates" => Some(Self::LifetimeUsageExpiringUpdates),
            "device_limited" => Some(Self::DeviceLimited),
            "user_limited" => Some(Self::UserLimited),
            "concurrent" => Some(Self::Concurrent),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseStatus {
    Draft,
    Active,
    Suspended,
    Expired,
    Revoked,
    Renewed,
}

impl LicenseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Suspended => "suspended",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Renewed => "renewed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "suspended" => Some(Self::Suspended),
            "expired" => Some(Self::Expired),
            "revoked" => Some(Self::Revoked),
            "renewed" => Some(Self::Renewed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateEntitlementStatus {
    Active,
    Expired,
    Suspended,
    Revoked,
}

impl UpdateEntitlementStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Expired => "expired",
            Self::Suspended => "suspended",
            Self::Revoked => "revoked",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "expired" => Some(Self::Expired),
            "suspended" => Some(Self::Suspended),
            "revoked" => Some(Self::Revoked),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsageStillValid {
    Yes,
    No,
    DependsOnLicenseExpiry,
}
