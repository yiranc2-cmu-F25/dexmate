use axum::{
    extract::{Query, State},
    Json,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    middleware::auth_middleware::AuthUser,
    models::auth::{
        CallbackResponse, LogoutRequest, MfaRequiredResponse, MfaVerifyEnrollRequest,
        MfaVerifyRequest, RefreshRequest, UserInfo, WorkosAuthorizationUrl, WorkosCallbackQuery,
    },
    services::auth_service::{AuthService, CallbackOutcome},
    utils::{errors::AppError, response::ApiResponse},
};

/// GET /auth/workos/login
/// Returns the WorkOS authorization URL for the frontend to redirect to.
pub async fn workos_login(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<WorkosAuthorizationUrl>>, AppError> {
    let auth_service = AuthService::new(&state);
    let (authorization_url, _state_param) = auth_service.workos_service.get_authorization_url();

    Ok(Json(ApiResponse::success(
        "Authorization URL generated",
        WorkosAuthorizationUrl { authorization_url },
    )))
}

/// GET /auth/workos/callback?code=...&state=...
/// WorkOS redirects here after SSO. Returns tokens or triggers MFA.
pub async fn workos_callback(
    State(state): State<Arc<AppState>>,
    Query(params): Query<WorkosCallbackQuery>,
) -> Result<Json<ApiResponse<CallbackResponse>>, AppError> {
    let auth_service = AuthService::new(&state);
    let outcome = auth_service
        .handle_workos_callback(&state, &params.code)
        .await?;

    match outcome {
        CallbackOutcome::Authenticated(tokens) => Ok(Json(ApiResponse::success(
            "Authentication successful",
            CallbackResponse::Token(tokens),
        ))),
        CallbackOutcome::MfaRequired { session_id } => Ok(Json(ApiResponse::success(
            "MFA verification required",
            CallbackResponse::MfaRequired(MfaRequiredResponse {
                mfa_required: true,
                session_id,
            }),
        ))),
    }
}

/// POST /auth/refresh
/// Exchange a refresh token for a new access + refresh token pair.
pub async fn refresh_token(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<ApiResponse<crate::models::auth::TokenResponse>>, AppError> {
    let auth_service = AuthService::new(&state);
    let tokens = auth_service
        .refresh_access_token(&state, &body.refresh_token)
        .await?;

    Ok(Json(ApiResponse::success("Token refreshed", tokens)))
}

/// POST /auth/logout
/// Revokes the provided refresh token.
pub async fn logout(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LogoutRequest>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let auth_service = AuthService::new(&state);
    auth_service.logout(&state, &body.refresh_token).await?;

    Ok(Json(ApiResponse::success_no_data("Logged out successfully")))
}

/// GET /auth/me
/// Returns the current user's profile. Requires a valid Bearer JWT.
pub async fn me(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
) -> Result<Json<ApiResponse<UserInfo>>, AppError> {
    let users = state.users.read().await;
    let user = users
        .iter()
        .find(|u| u.id == claims.sub)
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    Ok(Json(ApiResponse::success(
        "User info retrieved",
        UserInfo {
            id: user.id.clone(),
            email: user.email.clone(),
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
            role: user.role.to_string(),
            mfa_enabled: user.mfa_enabled,
        },
    )))
}

/// POST /auth/mfa/enroll
/// Generates a TOTP secret and otpauth URI for the current user.
/// The user scans the QR code in their authenticator app, then calls verify-enroll.
pub async fn mfa_enroll(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
) -> Result<Json<ApiResponse<crate::models::auth::MfaEnrollResponse>>, AppError> {
    let auth_service = AuthService::new(&state);
    let enroll_response = auth_service.enroll_mfa(&state, &claims.sub).await?;

    Ok(Json(ApiResponse::success(
        "Scan the QR code with your authenticator app, then call /auth/mfa/verify-enroll",
        enroll_response,
    )))
}

/// POST /auth/mfa/verify-enroll
/// Confirm TOTP enrollment by providing the first code from the authenticator app.
pub async fn mfa_verify_enroll(
    State(state): State<Arc<AppState>>,
    AuthUser(claims): AuthUser,
    Json(body): Json<MfaVerifyEnrollRequest>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    let auth_service = AuthService::new(&state);
    auth_service
        .verify_enroll_mfa(&state, &claims.sub, &body.code)
        .await?;

    Ok(Json(ApiResponse::success_no_data(
        "MFA enabled. You will be required to verify on next login.",
    )))
}

/// POST /auth/mfa/verify
/// Verify a TOTP code during login (after WorkOS callback returned mfa_required).
pub async fn mfa_verify(
    State(state): State<Arc<AppState>>,
    Json(body): Json<MfaVerifyRequest>,
) -> Result<Json<ApiResponse<crate::models::auth::TokenResponse>>, AppError> {
    let auth_service = AuthService::new(&state);
    let tokens = auth_service
        .verify_mfa_login(&state, &body.session_id, &body.code)
        .await?;

    Ok(Json(ApiResponse::success(
        "MFA verification successful",
        tokens,
    )))
}
