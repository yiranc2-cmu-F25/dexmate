use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    controllers::auth_controller::{
        logout, me, mfa_enroll, mfa_verify, mfa_verify_enroll, refresh_token, workos_callback,
        workos_login,
    },
};

pub fn auth_router() -> Router<Arc<AppState>> {
    Router::new()
        // WorkOS SSO
        .route("/workos/login", get(workos_login))
        .route("/workos/callback", get(workos_callback))
        // Token management
        .route("/refresh", post(refresh_token))
        .route("/logout", post(logout))
        // Current user
        .route("/me", get(me))
        // MFA
        .route("/mfa/enroll", post(mfa_enroll))
        .route("/mfa/verify-enroll", post(mfa_verify_enroll))
        .route("/mfa/verify", post(mfa_verify))
}
