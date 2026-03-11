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
use std::sync::Arc;

use crate::{
    app_state::AppState,
    models::claims::JwtClaims,
    services::jwt_service::JwtService,
    utils::errors::AppError,
};

/// Extractor that validates the Bearer JWT and injects the claims.
#[derive(Debug, Clone)]
pub struct AuthUser(pub JwtClaims);

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| {
                AppError::Unauthorized("Missing or malformed Authorization header".to_string())
                    .into_response()
            })?;

        let jwt_service =
            JwtService::new(state.config.jwt_secret.clone(), state.config.jwt_refresh_secret.clone());

        let claims = jwt_service
            .verify_access_token(bearer.token())
            .map_err(|e| e.into_response())?;

        Ok(AuthUser(claims))
    }
}
