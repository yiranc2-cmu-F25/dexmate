use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ── Platform ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Windows,
    #[serde(rename = "macos")]
    MacOS,
    Linux,
    Android,
    #[serde(rename = "ios")]
    IOS,
    Web,
}

// ── Per-platform download entry ───────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformRelease {
    pub platform: Platform,
    pub download_url: String,
    /// File size in bytes
    pub file_size: u64,
    /// SHA-256 hex digest
    pub checksum: String,
    pub download_count: u64,
}

// ── Package version ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageVersion {
    pub id: String,
    pub package_id: String,
    /// SemVer string, e.g. "1.2.3"
    pub version: String,
    pub changelog: String,
    pub platforms: Vec<PlatformRelease>,
    pub is_stable: bool,
    pub download_count: u64,
    pub created_at: DateTime<Utc>,
}

// ── Package ───────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Package {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub long_description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub icon: String,
    pub repository_url: Option<String>,
    pub website_url: Option<String>,
    pub author_id: String,
    pub author_name: String,
    pub is_featured: bool,
    pub total_downloads: u64,
    pub latest_version: Option<String>,
    pub avg_rating: f32,
    pub review_count: u32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ── Review ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageReview {
    pub id: String,
    pub package_id: String,
    pub author_id: String,
    pub author_name: String,
    /// 1–5
    pub rating: u8,
    pub title: String,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ── Request / Response DTOs ───────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct CreatePackageRequest {
    pub name: String,
    pub slug: String,
    pub description: String,
    pub long_description: String,
    pub category: String,
    pub tags: Vec<String>,
    pub icon: String,
    pub repository_url: Option<String>,
    pub website_url: Option<String>,
    pub author_id: String,
    pub author_name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePackageRequest {
    pub name: Option<String>,
    pub description: Option<String>,
    pub long_description: Option<String>,
    pub category: Option<String>,
    pub tags: Option<Vec<String>>,
    pub icon: Option<String>,
    pub repository_url: Option<String>,
    pub website_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVersionRequest {
    pub version: String,
    pub changelog: String,
    pub platforms: Vec<PlatformRelease>,
    pub is_stable: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateReviewRequest {
    pub author_id: String,
    pub author_name: String,
    /// 1–5
    pub rating: u8,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateReviewRequest {
    pub rating: Option<u8>,
    pub title: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct PackageQuery {
    pub search: Option<String>,
    pub category: Option<String>,
    pub featured: Option<bool>,
    pub tag: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DownloadRequest {
    pub platform: Platform,
}
