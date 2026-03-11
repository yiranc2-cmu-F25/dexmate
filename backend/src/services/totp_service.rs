use totp_rs::{Algorithm, Secret, TOTP};

use crate::utils::errors::AppError;

pub struct TotpService;

impl TotpService {
    pub fn new() -> Self {
        Self
    }

    /// Generate a new TOTP secret and return the base32-encoded string.
    pub fn generate_secret() -> Result<String, AppError> {
        let secret = Secret::generate_secret();
        match secret {
            Secret::Raw(bytes) => {
                let encoded = base32::encode(base32::Alphabet::RFC4648 { padding: false }, &bytes);
                Ok(encoded)
            }
            Secret::Encoded(s) => Ok(s),
        }
    }

    /// Build an otpauth URI for QR code generation.
    pub fn build_otpauth_uri(
        secret_base32: &str,
        email: &str,
        issuer: &str,
    ) -> Result<String, AppError> {
        let secret = Secret::Encoded(secret_base32.to_uppercase());
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            secret
                .to_bytes()
                .map_err(|e| AppError::TotpError(e.to_string()))?,
            Some(issuer.to_string()),
            email.to_string(),
        )
        .map_err(|e| AppError::TotpError(e.to_string()))?;

        Ok(totp.get_url())
    }

    /// Verify a TOTP code against the base32-encoded secret.
    pub fn verify_code(secret_base32: &str, code: &str) -> Result<bool, AppError> {
        let secret = Secret::Encoded(secret_base32.to_uppercase());
        let totp = TOTP::new(
            Algorithm::SHA1,
            6,
            1,
            30,
            secret
                .to_bytes()
                .map_err(|e| AppError::TotpError(e.to_string()))?,
            Some("DexMate".to_string()),
            "user@dexmate.io".to_string(),
        )
        .map_err(|e| AppError::TotpError(e.to_string()))?;

        Ok(totp.check_current(code).unwrap_or(false))
    }
}

impl Default for TotpService {
    fn default() -> Self {
        Self::new()
    }
}
