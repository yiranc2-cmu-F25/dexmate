use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ─── Status ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum WikiPageStatus {
    Draft,
    Published,
}

// ─── WikiPage ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiPage {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub parent_id: Option<String>,
    pub status: WikiPageStatus,
    pub author_id: String,
    pub author_name: String,
    pub display_order: i32,
    pub current_version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateWikiPageRequest {
    pub title: String,
    pub slug: String,
    pub content: String,
    pub parent_id: Option<String>,
    pub display_order: Option<i32>,
    pub change_summary: Option<String>,
    pub author_id: Option<String>,
    pub author_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateWikiPageRequest {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content: Option<String>,
    pub parent_id: Option<String>,
    pub display_order: Option<i32>,
    pub change_summary: Option<String>,
    pub editor_id: Option<String>,
    pub editor_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReorderWikiPageRequest {
    pub display_order: i32,
}

#[derive(Debug, Deserialize)]
pub struct WikiSearchQuery {
    pub q: Option<String>,
    pub status: Option<WikiPageStatus>,
}

// ─── WikiVersion ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WikiVersion {
    pub id: String,
    pub page_id: String,
    pub version: i32,
    pub title: String,
    pub content: String,
    pub change_summary: String,
    pub editor_id: String,
    pub editor_name: String,
    pub created_at: DateTime<Utc>,
}

// ─── Response types ───────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct WikiPageWithChildren {
    #[serde(flatten)]
    pub page: WikiPage,
    pub children: Vec<WikiPage>,
}

#[derive(Debug, Serialize)]
pub struct WikiSearchResult {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub status: WikiPageStatus,
    pub author_name: String,
    pub updated_at: DateTime<Utc>,
}
