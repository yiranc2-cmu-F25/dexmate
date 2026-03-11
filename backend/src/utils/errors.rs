use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use thiserror::Error;

use super::response::ApiResponse;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("WorkOS error: {0}")]
    WorkosError(String),

    #[error("JWT error: {0}")]
    JwtError(String),

    #[error("TOTP error: {0}")]
    TotpError(String),

    #[error("MFA required")]
    MfaRequired,

    #[error("Invalid MFA code")]
    InvalidMfaCode,

    #[error("MFA session not found or expired")]
    MfaSessionNotFound,

    #[error("MFA not enrolled")]
    MfaNotEnrolled,

    #[error("MFA already enrolled")]
    MfaAlreadyEnrolled,

    #[error("Token expired")]
    TokenExpired,

    #[error("Token revoked")]
    TokenRevoked,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
            AppError::WorkosError(msg) => (StatusCode::BAD_GATEWAY, msg.clone()),
            AppError::JwtError(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::TotpError(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::MfaRequired => {
                (StatusCode::UNAUTHORIZED, "MFA verification required".to_string())
            }
            AppError::InvalidMfaCode => {
                (StatusCode::UNAUTHORIZED, "Invalid MFA code".to_string())
            }
            AppError::MfaSessionNotFound => (
                StatusCode::UNAUTHORIZED,
                "MFA session not found or expired".to_string(),
            ),
            AppError::MfaNotEnrolled => (
                StatusCode::BAD_REQUEST,
                "MFA is not enrolled for this user".to_string(),
            ),
            AppError::MfaAlreadyEnrolled => (
                StatusCode::BAD_REQUEST,
                "MFA is already enrolled for this user".to_string(),
            ),
            AppError::TokenExpired => {
                (StatusCode::UNAUTHORIZED, "Token has expired".to_string())
            }
            AppError::TokenRevoked => {
                (StatusCode::UNAUTHORIZED, "Token has been revoked".to_string())
            }
        };

        (
            status,
            Json(ApiResponse::<()> {
                success: false,
                message,
                data: None,
            }),
        )
            .into_response()
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(e: jsonwebtoken::errors::Error) -> Self {
        use jsonwebtoken::errors::ErrorKind;
        match e.kind() {
            ErrorKind::ExpiredSignature => AppError::TokenExpired,
            _ => AppError::JwtError(e.to_string()),
        }
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::WorkosError(e.to_string())
    }
}
