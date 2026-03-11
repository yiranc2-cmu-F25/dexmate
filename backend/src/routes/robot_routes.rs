use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

use crate::{app_state::AppState, controllers::robot_controller::*};

pub fn robot_router() -> Router<Arc<AppState>> {
    Router::new()
        // Robots CRUD
        .route("/", get(list_robots).post(register_robot))
        .route("/:id", get(get_robot).put(update_robot).delete(delete_robot))
        // Connection control
        .route("/:id/connect", post(connect_robot))
        .route("/:id/disconnect", post(disconnect_robot))
        // API Keys
        .route("/:id/api-keys", get(list_api_keys).post(create_api_key))
        .route("/:id/api-keys/:key_id", delete(revoke_api_key))
        .route("/:id/api-keys/:key_id/rotate", post(rotate_api_key))
        // Permissions
        .route("/:id/permissions", get(list_permissions).post(grant_permission))
        .route("/:id/permissions/:perm_id", delete(revoke_permission))
        // Certificates
        .route("/:id/certificate", get(get_certificate))
        .route("/:id/certificate/renew", post(renew_certificate))
}
