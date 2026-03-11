use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    models::robot::{
        CreateApiKeyRequest, GrantPermissionRequest, RegisterRobotRequest, RobotListQuery,
        UpdateRobotRequest,
    },
    services::robot_service,
    utils::response::{ApiResponse, JsonResponse},
};

// ── Robots ────────────────────────────────────────────────────────────────────

pub async fn list_robots(
    State(state): State<Arc<AppState>>,
    Query(query): Query<RobotListQuery>,
) -> impl axum::response::IntoResponse {
    let robots = robot_service::list_robots(&state, query.status).await;
    JsonResponse(StatusCode::OK, ApiResponse::success("Fetched robots", robots))
}

pub async fn get_robot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match robot_service::get_robot(&state, &id).await {
        Some(r) => JsonResponse(StatusCode::OK, ApiResponse::success("Fetched robot", r)),
        None => JsonResponse(
            StatusCode::NOT_FOUND,
            ApiResponse::error("Robot not found"),
        ),
    }
}

pub async fn register_robot(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RegisterRobotRequest>,
) -> impl axum::response::IntoResponse {
    // In a no-auth setup we use a fixed owner ID
    match robot_service::register_robot(&state, body, "system".to_string()).await {
        Ok(r) => JsonResponse(StatusCode::CREATED, ApiResponse::success("Robot registered", r)),
        Err(e) => JsonResponse(StatusCode::CONFLICT, ApiResponse::error(e)),
    }
}

pub async fn update_robot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdateRobotRequest>,
) -> impl axum::response::IntoResponse {
    match robot_service::update_robot(&state, &id, body).await {
        Some(r) => JsonResponse(StatusCode::OK, ApiResponse::success("Robot updated", r)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Robot not found")),
    }
}

pub async fn delete_robot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    if robot_service::delete_robot(&state, &id).await {
        JsonResponse(StatusCode::OK, ApiResponse::success_no_data("Robot deleted"))
    } else {
        JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Robot not found"))
    }
}

pub async fn connect_robot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match robot_service::connect_robot(&state, &id).await {
        Some(r) => JsonResponse(StatusCode::OK, ApiResponse::success("Robot connected", r)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Robot not found")),
    }
}

pub async fn disconnect_robot(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match robot_service::disconnect_robot(&state, &id).await {
        Some(r) => JsonResponse(StatusCode::OK, ApiResponse::success("Robot disconnected", r)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Robot not found")),
    }
}

// ── API Keys ──────────────────────────────────────────────────────────────────

pub async fn list_api_keys(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
) -> impl axum::response::IntoResponse {
    let keys = robot_service::list_api_keys(&state, &robot_id).await;
    JsonResponse(StatusCode::OK, ApiResponse::success("Fetched API keys", keys))
}

pub async fn create_api_key(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
    Json(body): Json<CreateApiKeyRequest>,
) -> impl axum::response::IntoResponse {
    match robot_service::create_api_key(&state, &robot_id, body).await {
        Ok(r) => JsonResponse(StatusCode::CREATED, ApiResponse::success("API key created", r)),
        Err(e) => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error(e)),
    }
}

pub async fn revoke_api_key(
    State(state): State<Arc<AppState>>,
    Path((robot_id, key_id)): Path<(String, String)>,
) -> impl axum::response::IntoResponse {
    if robot_service::revoke_api_key(&state, &robot_id, &key_id).await {
        JsonResponse(StatusCode::OK, ApiResponse::success_no_data("API key revoked"))
    } else {
        JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("API key not found"))
    }
}

pub async fn rotate_api_key(
    State(state): State<Arc<AppState>>,
    Path((robot_id, key_id)): Path<(String, String)>,
) -> impl axum::response::IntoResponse {
    match robot_service::rotate_api_key(&state, &robot_id, &key_id).await {
        Some(r) => JsonResponse(StatusCode::OK, ApiResponse::success("API key rotated", r)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("API key not found")),
    }
}

// ── Permissions ───────────────────────────────────────────────────────────────

pub async fn list_permissions(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
) -> impl axum::response::IntoResponse {
    let perms = robot_service::list_permissions(&state, &robot_id).await;
    JsonResponse(StatusCode::OK, ApiResponse::success("Fetched permissions", perms))
}

pub async fn grant_permission(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
    Json(body): Json<GrantPermissionRequest>,
) -> impl axum::response::IntoResponse {
    match robot_service::grant_permission(&state, &robot_id, body, "system".to_string()).await {
        Ok(p) => JsonResponse(StatusCode::CREATED, ApiResponse::success("Permission granted", p)),
        Err(e) => JsonResponse(StatusCode::CONFLICT, ApiResponse::error(e)),
    }
}

pub async fn revoke_permission(
    State(state): State<Arc<AppState>>,
    Path((robot_id, perm_id)): Path<(String, String)>,
) -> impl axum::response::IntoResponse {
    if robot_service::revoke_permission(&state, &robot_id, &perm_id).await {
        JsonResponse(StatusCode::OK, ApiResponse::success_no_data("Permission revoked"))
    } else {
        JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Permission not found"))
    }
}

// ── Certificates ──────────────────────────────────────────────────────────────

pub async fn get_certificate(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
) -> impl axum::response::IntoResponse {
    match robot_service::get_certificate(&state, &robot_id).await {
        Some(c) => JsonResponse(StatusCode::OK, ApiResponse::success("Fetched certificate", c)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Certificate not found")),
    }
}

pub async fn renew_certificate(
    State(state): State<Arc<AppState>>,
    Path(robot_id): Path<String>,
) -> impl axum::response::IntoResponse {
    match robot_service::renew_certificate(&state, &robot_id).await {
        Some(c) => JsonResponse(StatusCode::OK, ApiResponse::success("Certificate renewed", c)),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Certificate not found for robot")),
    }
}
