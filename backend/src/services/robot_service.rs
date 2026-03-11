use std::sync::Arc;

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    app_state::AppState,
    models::robot::{
        ApiKeyCreatedResponse, ConnectionStatus, GrantPermissionRequest, Robot, RobotApiKey,
        RobotCertificate, RobotPermission,
    },
};

/// Generate a random API key string like "dex_<32 hex chars>"
fn generate_key() -> String {
    let bytes: Vec<u8> = (0..16).map(|_| rand::random::<u8>()).collect();
    let hex: String = bytes.iter().map(|b| format!("{:02x}", b)).collect();
    format!("dex_{}", hex)
}

fn mask_key(key: &str) -> String {
    if key.len() <= 8 {
        return "dex_••••••••".to_string();
    }
    let suffix = &key[key.len() - 4..];
    format!("dex_••••••••{}", suffix)
}

// ── Robots ────────────────────────────────────────────────────────────────────

pub async fn list_robots(state: &Arc<AppState>, status_filter: Option<ConnectionStatus>) -> Vec<Robot> {
    let robots = state.robots.read().await;
    robots
        .iter()
        .filter(|r| status_filter.as_ref().map_or(true, |s| &r.status == s))
        .cloned()
        .collect()
}

pub async fn get_robot(state: &Arc<AppState>, id: &str) -> Option<Robot> {
    let robots = state.robots.read().await;
    robots.iter().find(|r| r.id == id).cloned()
}

pub async fn register_robot(
    state: &Arc<AppState>,
    req: crate::models::robot::RegisterRobotRequest,
    owner_id: String,
) -> Result<Robot, String> {
    let mut robots = state.robots.write().await;

    if robots.iter().any(|r| r.serial_number == req.serial_number) {
        return Err(format!("Serial number '{}' already registered", req.serial_number));
    }

    let now = Utc::now();
    let robot = Robot {
        id: Uuid::new_v4().to_string(),
        serial_number: req.serial_number,
        name: req.name,
        model: req.model,
        firmware_version: req.firmware_version,
        ip_address: req.ip_address,
        status: ConnectionStatus::Offline,
        config: req.config.unwrap_or(serde_json::json!({})),
        owner_id,
        created_at: now,
        updated_at: now,
    };
    robots.push(robot.clone());
    Ok(robot)
}

pub async fn update_robot(
    state: &Arc<AppState>,
    id: &str,
    req: crate::models::robot::UpdateRobotRequest,
) -> Option<Robot> {
    let mut robots = state.robots.write().await;
    let robot = robots.iter_mut().find(|r| r.id == id)?;
    if let Some(name) = req.name {
        robot.name = name;
    }
    if let Some(fw) = req.firmware_version {
        robot.firmware_version = fw;
    }
    if let Some(ip) = req.ip_address {
        robot.ip_address = Some(ip);
    }
    if let Some(cfg) = req.config {
        robot.config = cfg;
    }
    robot.updated_at = Utc::now();
    Some(robot.clone())
}

pub async fn delete_robot(state: &Arc<AppState>, id: &str) -> bool {
    let mut robots = state.robots.write().await;
    let before = robots.len();
    robots.retain(|r| r.id != id);
    robots.len() < before
}

pub async fn connect_robot(state: &Arc<AppState>, id: &str) -> Option<Robot> {
    let mut robots = state.robots.write().await;
    let robot = robots.iter_mut().find(|r| r.id == id)?;
    robot.status = ConnectionStatus::Online;
    robot.updated_at = Utc::now();
    Some(robot.clone())
}

pub async fn disconnect_robot(state: &Arc<AppState>, id: &str) -> Option<Robot> {
    let mut robots = state.robots.write().await;
    let robot = robots.iter_mut().find(|r| r.id == id)?;
    robot.status = ConnectionStatus::Offline;
    robot.updated_at = Utc::now();
    Some(robot.clone())
}

// ── API Keys ──────────────────────────────────────────────────────────────────

pub async fn list_api_keys(state: &Arc<AppState>, robot_id: &str) -> Vec<RobotApiKey> {
    let keys = state.robot_api_keys.read().await;
    keys.iter()
        .filter(|k| k.robot_id == robot_id && !k.revoked)
        .map(|k| {
            let mut k = k.clone();
            k.key = None; // never expose full key in listings
            k
        })
        .collect()
}

pub async fn create_api_key(
    state: &Arc<AppState>,
    robot_id: &str,
    req: crate::models::robot::CreateApiKeyRequest,
) -> Result<ApiKeyCreatedResponse, String> {
    // Verify robot exists
    {
        let robots = state.robots.read().await;
        if !robots.iter().any(|r| r.id == robot_id) {
            return Err("Robot not found".to_string());
        }
    }

    let raw_key = generate_key();
    let now = Utc::now();
    let api_key = RobotApiKey {
        id: Uuid::new_v4().to_string(),
        robot_id: robot_id.to_string(),
        name: req.name,
        key: Some(raw_key.clone()),
        key_preview: mask_key(&raw_key),
        expires_at: req.expires_at,
        last_used_at: None,
        created_at: now,
        revoked: false,
    };

    let mut keys = state.robot_api_keys.write().await;
    keys.push(api_key.clone());

    Ok(ApiKeyCreatedResponse {
        api_key: {
            let mut display = api_key.clone();
            display.key = None; // key returned separately
            display
        },
        key: raw_key,
    })
}

pub async fn revoke_api_key(state: &Arc<AppState>, robot_id: &str, key_id: &str) -> bool {
    let mut keys = state.robot_api_keys.write().await;
    if let Some(k) = keys.iter_mut().find(|k| k.id == key_id && k.robot_id == robot_id) {
        k.revoked = true;
        return true;
    }
    false
}

pub async fn rotate_api_key(
    state: &Arc<AppState>,
    robot_id: &str,
    key_id: &str,
) -> Option<ApiKeyCreatedResponse> {
    let old_expires_at;
    let old_name;
    {
        let mut keys = state.robot_api_keys.write().await;
        let old = keys.iter_mut().find(|k| k.id == key_id && k.robot_id == robot_id && !k.revoked)?;
        old.revoked = true;
        old_expires_at = old.expires_at;
        old_name = old.name.clone();
    }

    let raw_key = generate_key();
    let now = Utc::now();
    let new_key = RobotApiKey {
        id: Uuid::new_v4().to_string(),
        robot_id: robot_id.to_string(),
        name: format!("{} (rotated)", old_name),
        key: Some(raw_key.clone()),
        key_preview: mask_key(&raw_key),
        expires_at: old_expires_at,
        last_used_at: None,
        created_at: now,
        revoked: false,
    };

    let mut keys = state.robot_api_keys.write().await;
    keys.push(new_key.clone());

    Some(ApiKeyCreatedResponse {
        api_key: {
            let mut display = new_key.clone();
            display.key = None;
            display
        },
        key: raw_key,
    })
}

// ── Permissions ───────────────────────────────────────────────────────────────

pub async fn list_permissions(state: &Arc<AppState>, robot_id: &str) -> Vec<RobotPermission> {
    let perms = state.robot_permissions.read().await;
    perms.iter().filter(|p| p.robot_id == robot_id).cloned().collect()
}

pub async fn grant_permission(
    state: &Arc<AppState>,
    robot_id: &str,
    req: GrantPermissionRequest,
    granted_by: String,
) -> Result<RobotPermission, String> {
    {
        let robots = state.robots.read().await;
        if !robots.iter().any(|r| r.id == robot_id) {
            return Err("Robot not found".to_string());
        }
    }

    {
        let perms = state.robot_permissions.read().await;
        if perms.iter().any(|p| {
            p.robot_id == robot_id
                && p.subject_type == req.subject_type
                && p.subject_id == req.subject_id
        }) {
            return Err("Permission already granted".to_string());
        }
    }

    let perm = RobotPermission {
        id: Uuid::new_v4().to_string(),
        robot_id: robot_id.to_string(),
        subject_type: req.subject_type,
        subject_id: req.subject_id,
        subject_name: req.subject_name,
        granted_by,
        created_at: Utc::now(),
    };

    state.robot_permissions.write().await.push(perm.clone());
    Ok(perm)
}

pub async fn revoke_permission(state: &Arc<AppState>, robot_id: &str, perm_id: &str) -> bool {
    let mut perms = state.robot_permissions.write().await;
    let before = perms.len();
    perms.retain(|p| !(p.id == perm_id && p.robot_id == robot_id));
    perms.len() < before
}

// ── Certificates ──────────────────────────────────────────────────────────────

pub async fn get_certificate(state: &Arc<AppState>, robot_id: &str) -> Option<RobotCertificate> {
    let certs = state.robot_certificates.read().await;
    certs.iter().find(|c| c.robot_id == robot_id).cloned()
}

pub async fn renew_certificate(state: &Arc<AppState>, robot_id: &str) -> Option<RobotCertificate> {
    let mut certs = state.robot_certificates.write().await;
    let now = Utc::now();

    if let Some(cert) = certs.iter_mut().find(|c| c.robot_id == robot_id) {
        cert.issued_at = now;
        cert.expires_at = now + Duration::days(365);
        cert.renewed_at = Some(now);
        cert.serial = format!("SN-{}", Uuid::new_v4().simple());
        return Some(cert.clone());
    }
    None
}
