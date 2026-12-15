use domain::{EntityId, EntityStatus, ProductCode};
use serde::{Deserialize, Serialize};

use crate::common::PageMeta;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminLoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminLoginResponse {
    pub admin_user_id: String,
    pub mfa_required: bool,
    /// Privileged admin must enroll TOTP before other admin APIs (when REQUIRE_ADMIN_MFA=1).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mfa_setup_required: bool,
    /// Short-lived MFA challenge token when `mfa_required` is true.
    /// Prefer this over the session cookie for cross-origin admin SPAs (pages.dev ↔ API).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mfa_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_expires_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminMfaVerifyRequest {
    pub code: String,
    /// Challenge token from login (`mfa_token`). Falls back to the session cookie when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mfa_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminMfaSetupResponse {
    pub secret: String,
    pub otpauth_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminMfaConfirmRequest {
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminForgotPasswordRequest {
    pub email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminForgotPasswordResponse {
    pub status: String,
    pub message: String,
    /// Present only when `PASSWORD_RESET_RETURN_TOKEN=1` and an account exists.
    /// Prefer email delivery once a mailer is configured; this is for operator UX without SMTP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reset_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminResetPasswordRequest {
    pub token: String,
    pub new_password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateProductRequest {
    pub product_code: ProductCode,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductResponse {
    pub id: EntityId,
    pub product_code: ProductCode,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub status: EntityStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductListResponse {
    pub items: Vec<ProductResponse>,
    pub page: PageMeta,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCustomerRequest {
    pub customer_code: String,
    pub company_name: String,
    /// Registered contact email (required for activation matching).
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCustomerRequest {
    pub company_name: String,
    /// Registered contact email (required for activation matching).
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    /// `active` or `inactive`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerResponse {
    pub id: EntityId,
    pub customer_code: String,
    pub company_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub status: EntityStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueLicenseRequest {
    pub customer_id: String,
    pub product_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_plan_id: Option<String>,
    /// Optional when `license_plan_id` is set (copied from the plan).
    #[serde(default)]
    pub license_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_days: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_entitlement_ends_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_channels: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueLicenseResponse {
    pub id: EntityId,
    pub license_key: String,
    pub license_key_hint: String,
    pub status: String,
    pub issued_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseResponse {
    pub id: EntityId,
    pub license_key_hint: String,
    pub customer_id: EntityId,
    pub product_id: EntityId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license_plan_id: Option<String>,
    pub license_type: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activation_limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grace_days: Option<i32>,
    pub starts_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_ends_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_channels: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub features: Option<Vec<String>>,
    pub created_at: String,
    pub updated_at: String,
}
