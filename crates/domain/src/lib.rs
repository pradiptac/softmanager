//! Shared domain identifiers and status vocabulary.
//!
//! Phase 1 establishes crate boundaries only. Concrete licensing rules land
//! in later phases inside `licensing-core` / `entitlement-core`.

use serde::{Deserialize, Serialize};

/// Opaque entity identifier (UUID string until Phase 2 schema lands).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EntityId(pub String);

/// Immutable product code such as `REMOTEDESK`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProductCode(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityStatus {
    Active,
    Inactive,
    Archived,
    Suspended,
    Revoked,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_code_round_trips_json() {
        let code = ProductCode("REMOTEDESK".into());
        let json = serde_json::to_string(&code).unwrap();
        let back: ProductCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, back);
    }
}
