use std::sync::Arc;

use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponse, Response},
    RequestPartsExt,
};
use axum_extra::{
    headers::{authorization::Bearer, Authorization},
    TypedHeader,
};

use crate::{
    app_state::AppState,
    models::{claims::JwtClaims, user::Role},
    services::jwt_service::JwtService,
    utils::errors::AppError,
};

/// Extractor that requires at least Admin role.
pub struct RequireAdmin(pub JwtClaims);

impl FromRequestParts<Arc<AppState>> for RequireAdmin {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let claims = extract_and_check_role(parts, state, &Role::Admin).await?;
        Ok(RequireAdmin(claims))
    }
}

/// Extractor that requires at least Moderator role.
pub struct RequireModerator(pub JwtClaims);

impl FromRequestParts<Arc<AppState>> for RequireModerator {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let claims = extract_and_check_role(parts, state, &Role::Moderator).await?;
        Ok(RequireModerator(claims))
    }
}

/// Extractor that requires at least Member role (any authenticated user).
pub struct RequireMember(pub JwtClaims);

impl FromRequestParts<Arc<AppState>> for RequireMember {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let claims = extract_and_check_role(parts, state, &Role::Member).await?;
        Ok(RequireMember(claims))
    }
}

async fn extract_and_check_role(
    parts: &mut Parts,
    state: &Arc<AppState>,
    minimum_role: &Role,
) -> Result<JwtClaims, Response> {
    let TypedHeader(Authorization(bearer)) = parts
        .extract::<TypedHeader<Authorization<Bearer>>>()
        .await
        .map_err(|_| {
            AppError::Unauthorized("Missing or malformed Authorization header".to_string())
                .into_response()
        })?;

    let jwt_service = JwtService::new(
        state.config.jwt_secret.clone(),
        state.config.jwt_refresh_secret.clone(),
    );

    let claims = jwt_service
        .verify_access_token(bearer.token())
        .map_err(|e| e.into_response())?;

    let user_role = parse_role(&claims.role).map_err(|e| e.into_response())?;

    if !user_role.has_at_least(minimum_role) {
        return Err(AppError::Forbidden(format!(
            "Requires at least {} role, but user has {}",
            minimum_role, claims.role
        ))
        .into_response());
    }

    Ok(claims)
}

fn parse_role(role_str: &str) -> Result<Role, AppError> {
    match role_str {
        "admin" => Ok(Role::Admin),
        "moderator" => Ok(Role::Moderator),
        "member" => Ok(Role::Member),
        other => Err(AppError::Unauthorized(format!("Unknown role: {}", other))),
    }
}

/// Functional helper: check role level given claims.
pub fn require_role(claims: &JwtClaims, minimum_role: &Role) -> Result<(), AppError> {
    let user_role = parse_role(&claims.role)?;
    if !user_role.has_at_least(minimum_role) {
        return Err(AppError::Forbidden(format!(
            "Requires at least {} role",
            minimum_role
        )));
    }
    Ok(())
}
