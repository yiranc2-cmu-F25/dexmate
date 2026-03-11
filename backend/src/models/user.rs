use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Member,
    Moderator,
    Admin,
}

impl Role {
    pub fn level(&self) -> u8 {
        match self {
            Role::Member => 0,
            Role::Moderator => 1,
            Role::Admin => 2,
        }
    }

    pub fn has_at_least(&self, minimum: &Role) -> bool {
        self.level() >= minimum.level()
    }
}

impl std::fmt::Display for Role {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Role::Admin => write!(f, "admin"),
            Role::Moderator => write!(f, "moderator"),
            Role::Member => write!(f, "member"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub workos_id: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub role: Role,
    pub mfa_enabled: bool,
    pub totp_secret: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl User {
    pub fn new(
        workos_id: String,
        email: String,
        first_name: String,
        last_name: String,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            workos_id,
            email,
            first_name,
            last_name,
            role: Role::Member,
            mfa_enabled: false,
            totp_secret: None,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenRecord {
    pub jti: String,
    pub user_id: String,
    pub expires_at: DateTime<Utc>,
    pub revoked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MfaPendingSession {
    pub session_id: String,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
}
