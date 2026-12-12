//! Shared request/response envelopes for the versioned REST API.
//!
//! Phase 3 will expand this into a full OpenAPI specification and JSON schemas.
//! Handlers must not invent ad-hoc response shapes outside these contracts.

use domain::ProductCode;
use serde::{Deserialize, Serialize};

pub const API_V1_PREFIX: &str = "/api/v1";

/// Minimal product summary shape reserved for Phase 3 OpenAPI expansion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductSummary {
    pub product_code: ProductCode,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub phase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageMeta {
    pub limit: u32,
    pub offset: u32,
    pub total: Option<u64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_response_serializes() {
        let body = HealthResponse {
            status: "ok".into(),
            service: "softmanager-api".into(),
            phase: "1".into(),
        };
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["status"], "ok");
    }
}
