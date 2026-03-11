use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    models::{
        auth::{MfaEnrollResponse, TokenResponse},
        user::{MfaPendingSession, RefreshTokenRecord, User},
    },
    services::{
        jwt_service::JwtService,
        totp_service::TotpService,
        workos_service::WorkosService,
    },
    utils::errors::AppError,
};

pub struct AuthService {
    pub jwt_service: JwtService,
    pub totp_service: TotpService,
    pub workos_service: WorkosService,
}

impl AuthService {
    pub fn new(state: &AppState) -> Self {
        Self {
            jwt_service: JwtService::new(
                state.config.jwt_secret.clone(),
                state.config.jwt_refresh_secret.clone(),
            ),
            totp_service: TotpService::new(),
            workos_service: WorkosService::new(state.config.clone()),
        }
    }

    /// Issue both access and refresh tokens for a user and persist the refresh record.
    pub async fn issue_tokens(
        &self,
        state: &Arc<AppState>,
        user_id: &str,
        email: &str,
        role: &str,
        mfa_verified: bool,
    ) -> Result<TokenResponse, AppError> {
        let access_token =
            self.jwt_service
                .sign_access_token(user_id, email, role, mfa_verified)?;
        let (refresh_token, jti) = self.jwt_service.sign_refresh_token(user_id)?;

        let record = RefreshTokenRecord {
            jti: jti.clone(),
            user_id: user_id.to_string(),
            expires_at: Utc::now() + chrono::Duration::days(7),
            revoked: false,
        };

        state.refresh_tokens.write().await.insert(jti, record);

        Ok(TokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: 900, // 15 minutes in seconds
        })
    }

    /// Handle WorkOS OAuth callback: find-or-create user, then check MFA.
    pub async fn handle_workos_callback(
        &self,
        state: &Arc<AppState>,
        code: &str,
    ) -> Result<CallbackOutcome, AppError> {
        let workos_response = self.workos_service.exchange_code(code).await?;
        let profile = &workos_response.profile;

        let workos_id = profile.id.clone();
        let email = profile.email.clone();
        let first_name = profile
            .first_name
            .clone()
            .unwrap_or_else(|| "Unknown".to_string());
        let last_name = profile.last_name.clone().unwrap_or_default();

        let user = {
            let mut users = state.users.write().await;
            if let Some(existing) = users.iter().find(|u| u.workos_id == workos_id) {
                existing.clone()
            } else {
                let new_user = User::new(workos_id, email, first_name, last_name);
                users.push(new_user.clone());
                new_user
            }
        };

        if user.mfa_enabled {
            let session_id = Uuid::new_v4().to_string();
            state.mfa_pending.write().await.insert(
                session_id.clone(),
                MfaPendingSession {
                    session_id: session_id.clone(),
                    user_id: user.id.clone(),
                    created_at: Utc::now(),
                },
            );
            return Ok(CallbackOutcome::MfaRequired { session_id });
        }

        let tokens = self
            .issue_tokens(state, &user.id, &user.email, &user.role.to_string(), false)
            .await?;

        Ok(CallbackOutcome::Authenticated(tokens))
    }

    /// Verify TOTP code during login (uses an mfa_pending session).
    pub async fn verify_mfa_login(
        &self,
        state: &Arc<AppState>,
        session_id: &str,
        code: &str,
    ) -> Result<TokenResponse, AppError> {
        let user_id = {
            let pending = state.mfa_pending.read().await;
            let session = pending
                .get(session_id)
                .ok_or(AppError::MfaSessionNotFound)?;

            let age_minutes = Utc::now()
                .signed_duration_since(session.created_at)
                .num_minutes();
            if age_minutes > 10 {
                return Err(AppError::MfaSessionNotFound);
            }

            session.user_id.clone()
        };

        let (totp_secret, email, role) = {
            let users = state.users.read().await;
            let user = users
                .iter()
                .find(|u| u.id == user_id)
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
            let secret = user.totp_secret.clone().ok_or(AppError::MfaNotEnrolled)?;
            (secret, user.email.clone(), user.role.to_string())
        };

        if !TotpService::verify_code(&totp_secret, code)? {
            return Err(AppError::InvalidMfaCode);
        }

        state.mfa_pending.write().await.remove(session_id);

        self.issue_tokens(state, &user_id, &email, &role, true)
            .await
    }

    /// Refresh access token using a valid, non-revoked refresh token (token rotation).
    pub async fn refresh_access_token(
        &self,
        state: &Arc<AppState>,
        refresh_token: &str,
    ) -> Result<TokenResponse, AppError> {
        let claims = self.jwt_service.verify_refresh_token(refresh_token)?;

        let is_valid = state
            .refresh_tokens
            .read()
            .await
            .get(&claims.jti)
            .map(|r| !r.revoked)
            .unwrap_or(false);

        if !is_valid {
            return Err(AppError::TokenRevoked);
        }

        let (email, role) = {
            let users = state.users.read().await;
            let user = users
                .iter()
                .find(|u| u.id == claims.sub)
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;
            (user.email.clone(), user.role.to_string())
        };

        // Revoke old refresh token before issuing a new one
        if let Some(record) = state.refresh_tokens.write().await.get_mut(&claims.jti) {
            record.revoked = true;
        }

        self.issue_tokens(state, &claims.sub, &email, &role, true)
            .await
    }

    /// Revoke a refresh token (logout).
    pub async fn logout(&self, state: &Arc<AppState>, refresh_token: &str) -> Result<(), AppError> {
        let claims = self.jwt_service.verify_refresh_token(refresh_token)?;
        if let Some(record) = state
            .refresh_tokens
            .write()
            .await
            .get_mut(&claims.jti)
        {
            record.revoked = true;
        }
        Ok(())
    }

    /// Begin TOTP enrollment for the current user.
    /// Stores the pending secret on the user (not yet active until verify-enroll).
    pub async fn enroll_mfa(
        &self,
        state: &Arc<AppState>,
        user_id: &str,
    ) -> Result<MfaEnrollResponse, AppError> {
        let email = {
            let users = state.users.read().await;
            let user = users
                .iter()
                .find(|u| u.id == user_id)
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

            if user.mfa_enabled {
                return Err(AppError::MfaAlreadyEnrolled);
            }
            user.email.clone()
        };

        let secret = TotpService::generate_secret()?;
        let otpauth_uri = TotpService::build_otpauth_uri(&secret, &email, "DexMate")?;

        // Save the pending secret (mfa_enabled stays false until verify-enroll)
        {
            let mut users = state.users.write().await;
            if let Some(user) = users.iter_mut().find(|u| u.id == user_id) {
                user.totp_secret = Some(secret.clone());
            }
        }

        Ok(MfaEnrollResponse { otpauth_uri, secret })
    }

    /// Confirm TOTP enrollment by verifying the first code from the authenticator app.
    pub async fn verify_enroll_mfa(
        &self,
        state: &Arc<AppState>,
        user_id: &str,
        code: &str,
    ) -> Result<(), AppError> {
        let totp_secret = {
            let users = state.users.read().await;
            let user = users
                .iter()
                .find(|u| u.id == user_id)
                .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

            if user.mfa_enabled {
                return Err(AppError::MfaAlreadyEnrolled);
            }

            user.totp_secret.clone().ok_or(AppError::MfaNotEnrolled)?
        };

        if !TotpService::verify_code(&totp_secret, code)? {
            return Err(AppError::InvalidMfaCode);
        }

        let mut users = state.users.write().await;
        if let Some(user) = users.iter_mut().find(|u| u.id == user_id) {
            user.mfa_enabled = true;
        }

        Ok(())
    }
}

pub enum CallbackOutcome {
    Authenticated(TokenResponse),
    MfaRequired { session_id: String },
}
