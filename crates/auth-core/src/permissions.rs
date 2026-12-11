//! Static role → permission map matching seeded admin_roles / admin_permissions.
//! Database assignments remain authoritative for user↔role; this table documents
//! the intended least-privilege defaults for Phase 4+.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoleCode {
    SuperAdmin,
    LicenseAdmin,
    ReleaseManager,
    SupportOperator,
    Auditor,
}

impl RoleCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SuperAdmin => "super_admin",
            Self::LicenseAdmin => "license_admin",
            Self::ReleaseManager => "release_manager",
            Self::SupportOperator => "support_operator",
            Self::Auditor => "auditor",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "super_admin" => Some(Self::SuperAdmin),
            "license_admin" => Some(Self::LicenseAdmin),
            "release_manager" => Some(Self::ReleaseManager),
            "support_operator" => Some(Self::SupportOperator),
            "auditor" => Some(Self::Auditor),
            _ => None,
        }
    }
}

/// Default permissions granted to each role (least privilege).
pub const ROLE_PERMISSIONS: &[(RoleCode, &[&str])] = &[
    (
        RoleCode::SuperAdmin,
        &[
            "products.read",
            "products.write",
            "licenses.read",
            "licenses.write",
            "releases.write",
            "admins.write",
            "audit.read",
        ],
    ),
    (
        RoleCode::LicenseAdmin,
        &[
            "products.read",
            "licenses.read",
            "licenses.write",
            "audit.read",
        ],
    ),
    (
        RoleCode::ReleaseManager,
        &["products.read", "releases.write", "audit.read"],
    ),
    (
        RoleCode::SupportOperator,
        &["products.read", "licenses.read", "audit.read"],
    ),
    (
        RoleCode::Auditor,
        &["products.read", "licenses.read", "audit.read"],
    ),
];

pub fn has_permission(role_codes: &[String], permission: &str) -> bool {
    role_codes.iter().any(|role| {
        RoleCode::parse(role)
            .and_then(|rc| {
                ROLE_PERMISSIONS
                    .iter()
                    .find(|(r, _)| *r == rc)
                    .map(|(_, perms)| perms.contains(&permission))
            })
            .unwrap_or(false)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn support_cannot_write_releases() {
        let roles = vec!["support_operator".into()];
        assert!(has_permission(&roles, "licenses.read"));
        assert!(!has_permission(&roles, "releases.write"));
        assert!(!has_permission(&roles, "admins.write"));
    }

    #[test]
    fn super_admin_has_all_listed() {
        let roles = vec!["super_admin".into()];
        assert!(has_permission(&roles, "admins.write"));
        assert!(has_permission(&roles, "releases.write"));
    }
}
