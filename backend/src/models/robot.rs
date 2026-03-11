use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ── Enums ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ConnectionStatus {
    Online,
    Offline,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum PermissionSubjectType {
    User,
    Group,
}

// ── Domain Models ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Robot {
    pub id: String,
    pub serial_number: String,
    pub name: String,
    pub model: String,
    pub firmware_version: String,
    pub ip_address: Option<String>,
    pub status: ConnectionStatus,
    pub config: serde_json::Value,
    pub owner_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotApiKey {
    pub id: String,
    pub robot_id: String,
    pub name: String,
    /// The actual key value — only returned on creation/rotation
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Masked representation for listing (e.g. "dex_••••••••abcd")
    pub key_preview: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotPermission {
    pub id: String,
    pub robot_id: String,
    pub subject_type: PermissionSubjectType,
    pub subject_id: String,
    pub subject_name: String,
    pub granted_by: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RobotCertificate {
    pub id: String,
    pub robot_id: String,
    pub serial: String,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub renewed_at: Option<DateTime<Utc>>,
    pub issuer: String,
}

// ── Request / Response DTOs ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct RegisterRobotRequest {
    pub serial_number: String,
    pub name: String,
    pub model: String,
    pub firmware_version: String,
    pub ip_address: Option<String>,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRobotRequest {
    pub name: Option<String>,
    pub firmware_version: Option<String>,
    pub ip_address: Option<String>,
    pub config: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct GrantPermissionRequest {
    pub subject_type: PermissionSubjectType,
    pub subject_id: String,
    pub subject_name: String,
}

#[derive(Debug, Serialize)]
pub struct ApiKeyCreatedResponse {
    pub api_key: RobotApiKey,
    /// Full key — only shown once
    pub key: String,
}

#[derive(Debug, Deserialize)]
pub struct RobotListQuery {
    pub status: Option<ConnectionStatus>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}
