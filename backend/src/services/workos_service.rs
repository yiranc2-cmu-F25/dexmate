use reqwest::Client;
use serde_json::json;
use uuid::Uuid;

use crate::{
    app_state::AppConfig,
    models::auth::{WorkosProfile, WorkosTokenResponse},
    utils::errors::AppError,
};

pub struct WorkosService {
    client: Client,
    config: AppConfig,
}

impl WorkosService {
    pub fn new(config: AppConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    /// Build the WorkOS SSO authorization URL with a random state parameter.
    /// Returns (url, state).
    pub fn get_authorization_url(&self) -> (String, String) {
        let state = Uuid::new_v4().to_string();
        let url = format!(
            "https://api.workos.com/sso/authorize?client_id={}&redirect_uri={}&response_type=code&state={}",
            percent_encode(&self.config.workos_client_id),
            percent_encode(&self.config.workos_redirect_uri),
            percent_encode(&state),
        );
        (url, state)
    }

    /// Exchange an authorization code for an access token and embedded user profile.
    pub async fn exchange_code(&self, code: &str) -> Result<WorkosTokenResponse, AppError> {
        let body = json!({
            "client_id": self.config.workos_client_id,
            "client_secret": self.config.workos_api_key,
            "code": code,
            "grant_type": "authorization_code",
        });

        let response = self
            .client
            .post("https://api.workos.com/sso/token")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::WorkosError(format!("Request failed: {e}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::WorkosError(format!(
                "WorkOS token exchange failed ({status}): {body}"
            )));
        }

        response
            .json::<WorkosTokenResponse>()
            .await
            .map_err(|e| AppError::WorkosError(format!("Failed to parse WorkOS response: {e}")))
    }

    /// Fetch the WorkOS user profile using an access token.
    pub async fn get_profile(&self, access_token: &str) -> Result<WorkosProfile, AppError> {
        let response = self
            .client
            .get("https://api.workos.com/sso/profile")
            .bearer_auth(access_token)
            .send()
            .await
            .map_err(|e| AppError::WorkosError(format!("Request failed: {e}")))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|_| "Unknown error".to_string());
            return Err(AppError::WorkosError(format!(
                "WorkOS profile fetch failed ({status}): {body}"
            )));
        }

        response
            .json::<WorkosProfile>()
            .await
            .map_err(|e| AppError::WorkosError(format!("Failed to parse WorkOS profile: {e}")))
    }
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            other => out.push_str(&format!("%{:02X}", other)),
        }
    }
    out
}
