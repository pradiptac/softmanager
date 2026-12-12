//! Language-neutral API and domain contract layer for `/api/v1`.
//!
//! OpenAPI: `openapi/openapi.yaml`
//! JSON Schema / SDK vectors: `schemas/`, `../../sdks/shared-test-vectors/`
//!
//! Handlers must not invent ad-hoc shapes outside these types.

use domain::{EntityId, EntityStatus, ProductCode};
use serde::{Deserialize, Serialize};

pub const API_V1_PREFIX: &str = "/api/v1";
pub const API_MAJOR_VERSION: u32 = 1;

mod admin;
mod client;
mod common;
mod lease;
mod manifest;

pub use admin::*;
pub use client::*;
pub use common::*;
pub use lease::*;
pub use manifest::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub phase: String,
    /// Softmanager platform semver (see repository VERSION / CHANGELOG.md).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductSummary {
    pub id: EntityId,
    pub product_code: ProductCode,
    pub name: String,
    pub status: EntityStatus,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn health_response_serializes() {
        let body = HealthResponse {
            status: "ok".into(),
            service: "softmanager-api".into(),
            phase: "3".into(),
            version: Some("1.0.0".into()),
        };
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["status"], "ok");
    }

    #[test]
    fn error_envelope_matches_spec_shape() {
        let err = ApiErrorBody {
            error: ApiErrorDetail {
                code: "LICENSE_EXPIRED".into(),
                message: "The license is not currently valid.".into(),
                request_id: Some("req_test".into()),
                retryable: false,
            },
        };
        let v = serde_json::to_value(&err).unwrap();
        assert_eq!(v["error"]["code"], "LICENSE_EXPIRED");
        assert_eq!(v["error"]["retryable"], false);
    }

    #[test]
    fn activate_request_round_trip_vector() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let path = root.join("../../sdks/shared-test-vectors/activate_request.json");
        let raw = fs::read_to_string(&path).expect("activate_request.json");
        let req: ActivateLicenseRequest = serde_json::from_str(&raw).unwrap();
        assert_eq!(req.product_code.0, "REMOTEDESK");
        assert_eq!(req.device.device_id, "stable-client-generated-id");
        let again = serde_json::to_value(&req).unwrap();
        let expected: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(again, expected);
    }

    #[test]
    fn openapi_file_exists_and_mentions_activate() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let yaml = fs::read_to_string(root.join("openapi/openapi.yaml")).unwrap();
        assert!(yaml.contains("/api/v1/licenses/activate"));
        assert!(yaml.contains("LICENSE_EXPIRED"));
    }
}
