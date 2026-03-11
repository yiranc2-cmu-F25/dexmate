use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

use crate::models::{
    forum::{Bookmark, Category, ModerationLog, Reaction, Reply, Report, Tag, Topic},
    robot::{Robot, RobotApiKey, RobotCertificate, RobotPermission},
    software::{Package, PackageReview, PackageVersion},
    user::{MfaPendingSession, RefreshTokenRecord, User},
    wiki::{WikiPage, WikiVersion},
};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub workos_api_key: String,
    pub workos_client_id: String,
    pub workos_redirect_uri: String,
    pub jwt_secret: String,
    pub jwt_refresh_secret: String,
    pub server_port: u16,
    pub frontend_url: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            workos_api_key: std::env::var("WORKOS_API_KEY")
                .unwrap_or_else(|_| "sk_test_placeholder".to_string()),
            workos_client_id: std::env::var("WORKOS_CLIENT_ID")
                .unwrap_or_else(|_| "client_placeholder".to_string()),
            workos_redirect_uri: std::env::var("WORKOS_REDIRECT_URI")
                .unwrap_or_else(|_| "http://localhost:5173/auth/callback".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "default_jwt_secret_change_in_production_32c".to_string()),
            jwt_refresh_secret: std::env::var("JWT_REFRESH_SECRET")
                .unwrap_or_else(|_| "default_refresh_secret_change_in_production32".to_string()),
            server_port: std::env::var("SERVER_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8080),
            frontend_url: std::env::var("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:5173".to_string()),
        }
    }
}

#[derive(Debug)]
pub struct AppState {
    // ── Auth ──────────────────────────────────────────────────────────────
    pub users: Arc<RwLock<Vec<User>>>,
    pub refresh_tokens: Arc<RwLock<HashMap<String, RefreshTokenRecord>>>,
    pub mfa_pending: Arc<RwLock<HashMap<String, MfaPendingSession>>>,
    pub config: AppConfig,

    // ── Forum ─────────────────────────────────────────────────────────────
    pub forum_categories: Arc<RwLock<Vec<Category>>>,
    pub forum_topics: Arc<RwLock<Vec<Topic>>>,
    pub forum_replies: Arc<RwLock<Vec<Reply>>>,
    pub forum_tags: Arc<RwLock<Vec<Tag>>>,
    pub forum_reactions: Arc<RwLock<Vec<Reaction>>>,
    pub forum_bookmarks: Arc<RwLock<Vec<Bookmark>>>,
    pub forum_reports: Arc<RwLock<Vec<Report>>>,
    pub forum_moderation_logs: Arc<RwLock<Vec<ModerationLog>>>,

    // ── Wiki ──────────────────────────────────────────────────────────────
    pub wiki_pages: Arc<RwLock<Vec<WikiPage>>>,
    pub wiki_versions: Arc<RwLock<Vec<WikiVersion>>>,

    // ── Software Hub ──────────────────────────────────────────────────────
    pub software_packages: Arc<RwLock<Vec<Package>>>,
    pub software_versions: Arc<RwLock<Vec<PackageVersion>>>,
    pub software_reviews: Arc<RwLock<Vec<PackageReview>>>,
    pub software_categories: Arc<RwLock<Vec<String>>>,

    // ── Robot Management ──────────────────────────────────────────────────
    pub robots: Arc<RwLock<Vec<Robot>>>,
    pub robot_api_keys: Arc<RwLock<Vec<RobotApiKey>>>,
    pub robot_permissions: Arc<RwLock<Vec<RobotPermission>>>,
    pub robot_certificates: Arc<RwLock<Vec<RobotCertificate>>>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            users: Arc::new(RwLock::new(Vec::new())),
            refresh_tokens: Arc::new(RwLock::new(HashMap::new())),
            mfa_pending: Arc::new(RwLock::new(HashMap::new())),
            config,
            forum_categories: Arc::new(RwLock::new(Vec::new())),
            forum_topics: Arc::new(RwLock::new(Vec::new())),
            forum_replies: Arc::new(RwLock::new(Vec::new())),
            forum_tags: Arc::new(RwLock::new(Vec::new())),
            forum_reactions: Arc::new(RwLock::new(Vec::new())),
            forum_bookmarks: Arc::new(RwLock::new(Vec::new())),
            forum_reports: Arc::new(RwLock::new(Vec::new())),
            forum_moderation_logs: Arc::new(RwLock::new(Vec::new())),
            wiki_pages: Arc::new(RwLock::new(Vec::new())),
            wiki_versions: Arc::new(RwLock::new(Vec::new())),
            software_packages: Arc::new(RwLock::new(Vec::new())),
            software_versions: Arc::new(RwLock::new(Vec::new())),
            software_reviews: Arc::new(RwLock::new(Vec::new())),
            software_categories: Arc::new(RwLock::new(Vec::new())),
            robots: Arc::new(RwLock::new(Vec::new())),
            robot_api_keys: Arc::new(RwLock::new(Vec::new())),
            robot_permissions: Arc::new(RwLock::new(Vec::new())),
            robot_certificates: Arc::new(RwLock::new(Vec::new())),
        }
    }
}
