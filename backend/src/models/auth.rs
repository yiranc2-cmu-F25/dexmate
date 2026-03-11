use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct WorkosCallbackQuery {
    pub code: String,
    pub state: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MfaRequiredResponse {
    pub mfa_required: bool,
    pub session_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CallbackResponse {
    Token(TokenResponse),
    MfaRequired(MfaRequiredResponse),
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    pub refresh_token: String,
}

#[derive(Debug, Deserialize)]
pub struct MfaVerifyRequest {
    pub session_id: String,
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct MfaVerifyEnrollRequest {
    pub code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MfaEnrollResponse {
    pub otpauth_uri: String,
    pub secret: String,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: String,
    pub mfa_enabled: bool,
}

/// WorkOS SSO token exchange response
#[derive(Debug, Serialize, Deserialize)]
pub struct WorkosTokenResponse {
    pub access_token: String,
    pub profile: WorkosProfile,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkosProfile {
    pub id: String,
    pub email: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub organization_id: Option<String>,
    pub connection_id: Option<String>,
    pub connection_type: Option<String>,
    pub idp_id: Option<String>,
    pub object: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkosAuthorizationUrl {
    pub authorization_url: String,
}
