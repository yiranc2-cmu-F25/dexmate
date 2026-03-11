use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

use crate::{
    models::claims::{JwtClaims, RefreshClaims},
    utils::errors::AppError,
};

pub struct JwtService {
    access_secret: String,
    refresh_secret: String,
}

impl JwtService {
    pub fn new(access_secret: String, refresh_secret: String) -> Self {
        Self {
            access_secret,
            refresh_secret,
        }
    }

    /// Sign an access token valid for 15 minutes.
    pub fn sign_access_token(
        &self,
        user_id: &str,
        email: &str,
        role: &str,
        mfa_verified: bool,
    ) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = (now + Duration::minutes(15)).timestamp() as usize;
        let iat = now.timestamp() as usize;

        let claims = JwtClaims {
            sub: user_id.to_string(),
            email: email.to_string(),
            role: role.to_string(),
            mfa_verified,
            exp,
            iat,
            jti: Uuid::new_v4().to_string(),
        };

        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.access_secret.as_bytes()),
        )
        .map_err(|e| AppError::JwtError(e.to_string()))
    }

    /// Sign a refresh token valid for 7 days. Returns (token, jti).
    pub fn sign_refresh_token(&self, user_id: &str) -> Result<(String, String), AppError> {
        let now = Utc::now();
        let exp = (now + Duration::days(7)).timestamp() as usize;
        let iat = now.timestamp() as usize;
        let jti = Uuid::new_v4().to_string();

        let claims = RefreshClaims {
            sub: user_id.to_string(),
            token_type: "refresh".to_string(),
            exp,
            iat,
            jti: jti.clone(),
        };

        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.refresh_secret.as_bytes()),
        )
        .map_err(|e| AppError::JwtError(e.to_string()))?;

        Ok((token, jti))
    }

    pub fn verify_access_token(&self, token: &str) -> Result<JwtClaims, AppError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;

        decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(self.access_secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(AppError::from)
    }

    pub fn verify_refresh_token(&self, token: &str) -> Result<RefreshClaims, AppError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;

        decode::<RefreshClaims>(
            token,
            &DecodingKey::from_secret(self.refresh_secret.as_bytes()),
            &validation,
        )
        .map(|data| data.claims)
        .map_err(AppError::from)
    }
}
