use std::sync::Arc;

use chrono::Utc;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    models::wiki::{
        CreateWikiPageRequest, ReorderWikiPageRequest, UpdateWikiPageRequest, WikiPage,
        WikiPageStatus, WikiSearchResult, WikiVersion,
    },
};

// ─── Seed ─────────────────────────────────────────────────────────────────────

pub async fn seed_wiki_data(state: &Arc<AppState>) {
    let mut pages = state.wiki_pages.write().await;
    let mut versions = state.wiki_versions.write().await;

    if !pages.is_empty() {
        return;
    }

    let now = Utc::now();

    // Root-level pages
    let page1_id = Uuid::new_v4().to_string();
    let page2_id = Uuid::new_v4().to_string();
    let page3_id = Uuid::new_v4().to_string();

    // Child pages
    let page4_id = Uuid::new_v4().to_string();
    let page5_id = Uuid::new_v4().to_string();
    let page6_id = Uuid::new_v4().to_string();

    let mock_pages = vec![
        WikiPage {
            id: page1_id.clone(),
            title: "Getting Started".to_string(),
            slug: "getting-started".to_string(),
            content: "<h1>Getting Started with DexMate</h1><p>Welcome to the DexMate platform documentation. This guide will help you get up and running quickly.</p><h2>Prerequisites</h2><ul><li>A valid DexMate account</li><li>A compatible robot device</li><li>Network connectivity</li></ul>".to_string(),
            parent_id: None,
            status: WikiPageStatus::Published,
            author_id: "user-001".to_string(),
            author_name: "Alice Chen".to_string(),
            display_order: 1,
            current_version: 2,
            created_at: now - chrono::Duration::days(30),
            updated_at: now - chrono::Duration::days(5),
            published_at: Some(now - chrono::Duration::days(28)),
        },
        WikiPage {
            id: page2_id.clone(),
            title: "Robot Management".to_string(),
            slug: "robot-management".to_string(),
            content: "<h1>Robot Management</h1><p>Learn how to register, configure, and manage your robotic devices on DexMate.</p><h2>Registering a Robot</h2><p>Navigate to the Robot Management section and click <strong>Add Robot</strong>. Enter the serial number found on the back of your device.</p>".to_string(),
            parent_id: None,
            status: WikiPageStatus::Published,
            author_id: "user-002".to_string(),
            author_name: "Bob Liu".to_string(),
            display_order: 2,
            current_version: 3,
            created_at: now - chrono::Duration::days(25),
            updated_at: now - chrono::Duration::days(2),
            published_at: Some(now - chrono::Duration::days(24)),
        },
        WikiPage {
            id: page3_id.clone(),
            title: "API Reference".to_string(),
            slug: "api-reference".to_string(),
            content: "<h1>API Reference</h1><p>Complete reference documentation for the DexMate REST API.</p><h2>Authentication</h2><p>All API requests must include a valid JWT token in the Authorization header.</p><pre><code>Authorization: Bearer &lt;your-token&gt;</code></pre>".to_string(),
            parent_id: None,
            status: WikiPageStatus::Published,
            author_id: "user-001".to_string(),
            author_name: "Alice Chen".to_string(),
            display_order: 3,
            current_version: 1,
            created_at: now - chrono::Duration::days(20),
            updated_at: now - chrono::Duration::days(20),
            published_at: Some(now - chrono::Duration::days(19)),
        },
        WikiPage {
            id: page4_id.clone(),
            title: "Installation Guide".to_string(),
            slug: "getting-started-installation".to_string(),
            content: "<h1>Installation</h1><p>Follow these steps to install DexMate on your system.</p><h2>System Requirements</h2><p>Minimum: 4 CPU cores, 8 GB RAM, 50 GB disk space.</p>".to_string(),
            parent_id: Some(page1_id.clone()),
            status: WikiPageStatus::Published,
            author_id: "user-002".to_string(),
            author_name: "Bob Liu".to_string(),
            display_order: 1,
            current_version: 1,
            created_at: now - chrono::Duration::days(28),
            updated_at: now - chrono::Duration::days(28),
            published_at: Some(now - chrono::Duration::days(27)),
        },
        WikiPage {
            id: page5_id.clone(),
            title: "API Keys".to_string(),
            slug: "robot-management-api-keys".to_string(),
            content: "<h1>Managing API Keys</h1><p>API keys allow programmatic access to robot control endpoints.</p><h2>Generating a Key</h2><p>Go to Robot settings, select <em>API Keys</em>, and click <strong>Generate New Key</strong>.</p>".to_string(),
            parent_id: Some(page2_id.clone()),
            status: WikiPageStatus::Published,
            author_id: "user-003".to_string(),
            author_name: "Carol Wang".to_string(),
            display_order: 1,
            current_version: 2,
            created_at: now - chrono::Duration::days(22),
            updated_at: now - chrono::Duration::days(10),
            published_at: Some(now - chrono::Duration::days(21)),
        },
        WikiPage {
            id: page6_id.clone(),
            title: "Advanced Configuration (Draft)".to_string(),
            slug: "advanced-configuration".to_string(),
            content: "<h1>Advanced Configuration</h1><p>Work in progress — detailed advanced settings coming soon.</p>".to_string(),
            parent_id: None,
            status: WikiPageStatus::Draft,
            author_id: "user-001".to_string(),
            author_name: "Alice Chen".to_string(),
            display_order: 4,
            current_version: 1,
            created_at: now - chrono::Duration::days(3),
            updated_at: now - chrono::Duration::days(1),
            published_at: None,
        },
    ];

    let page_ids = [
        &page1_id, &page2_id, &page3_id, &page4_id, &page5_id, &page6_id,
    ];
    let titles = [
        "Getting Started",
        "Robot Management",
        "API Reference",
        "Installation Guide",
        "API Keys",
        "Advanced Configuration (Draft)",
    ];
    let summaries = [
        "Initial creation",
        "Updated prerequisites section",
        "Added firmware details",
        "Minor corrections",
        "Added API key rotation section",
        "Initial draft",
    ];
    let authors = [
        ("user-001", "Alice Chen"),
        ("user-002", "Bob Liu"),
        ("user-001", "Alice Chen"),
        ("user-002", "Bob Liu"),
        ("user-003", "Carol Wang"),
        ("user-001", "Alice Chen"),
    ];

    let mut mock_versions: Vec<WikiVersion> = Vec::new();

    for (i, page_id) in page_ids.iter().enumerate() {
        let ver_count = mock_pages[i].current_version;
        for v in 1..=ver_count {
            mock_versions.push(WikiVersion {
                id: Uuid::new_v4().to_string(),
                page_id: (*page_id).clone(),
                version: v,
                title: titles[i].to_string(),
                content: mock_pages[i].content.clone(),
                change_summary: if v == 1 {
                    "Initial creation".to_string()
                } else {
                    summaries[i].to_string()
                },
                editor_id: authors[i].0.to_string(),
                editor_name: authors[i].1.to_string(),
                created_at: now - chrono::Duration::days(30 - (v as i64) * 2),
            });
        }
    }

    *pages = mock_pages;
    *versions = mock_versions;
}

// ─── CRUD ─────────────────────────────────────────────────────────────────────

pub async fn list_pages(
    state: &Arc<AppState>,
    status_filter: Option<WikiPageStatus>,
) -> Vec<WikiPage> {
    let pages = state.wiki_pages.read().await;
    pages
        .iter()
        .filter(|p| {
            if let Some(ref s) = status_filter {
                &p.status == s
            } else {
                true
            }
        })
        .cloned()
        .collect()
}

pub async fn get_page_by_id(state: &Arc<AppState>, id: &str) -> Option<WikiPage> {
    let pages = state.wiki_pages.read().await;
    pages.iter().find(|p| p.id == id).cloned()
}

pub async fn get_page_by_slug(state: &Arc<AppState>, slug: &str) -> Option<WikiPage> {
    let pages = state.wiki_pages.read().await;
    pages.iter().find(|p| p.slug == slug).cloned()
}

pub async fn get_children(state: &Arc<AppState>, parent_id: &str) -> Vec<WikiPage> {
    let pages = state.wiki_pages.read().await;
    let mut children: Vec<WikiPage> = pages
        .iter()
        .filter(|p| p.parent_id.as_deref() == Some(parent_id))
        .cloned()
        .collect();
    children.sort_by_key(|p| p.display_order);
    children
}

pub async fn create_page(
    state: &Arc<AppState>,
    req: CreateWikiPageRequest,
) -> Result<WikiPage, String> {
    let mut pages = state.wiki_pages.write().await;

    // Slug uniqueness check
    if pages.iter().any(|p| p.slug == req.slug) {
        return Err(format!("Slug '{}' is already in use", req.slug));
    }

    let now = Utc::now();
    let page_id = Uuid::new_v4().to_string();

    let page = WikiPage {
        id: page_id.clone(),
        title: req.title.clone(),
        slug: req.slug,
        content: req.content.clone(),
        parent_id: req.parent_id,
        status: WikiPageStatus::Draft,
        author_id: req.author_id.unwrap_or_else(|| "anonymous".to_string()),
        author_name: req.author_name.unwrap_or_else(|| "Anonymous".to_string()),
        display_order: req.display_order.unwrap_or(0),
        current_version: 1,
        created_at: now,
        updated_at: now,
        published_at: None,
    };

    pages.push(page.clone());
    drop(pages);

    // Record initial version
    let mut versions = state.wiki_versions.write().await;
    versions.push(WikiVersion {
        id: Uuid::new_v4().to_string(),
        page_id,
        version: 1,
        title: req.title,
        content: req.content,
        change_summary: req.change_summary.unwrap_or_else(|| "Initial creation".to_string()),
        editor_id: page.author_id.clone(),
        editor_name: page.author_name.clone(),
        created_at: now,
    });

    Ok(page)
}

pub async fn update_page(
    state: &Arc<AppState>,
    id: &str,
    req: UpdateWikiPageRequest,
) -> Result<WikiPage, String> {
    let mut pages = state.wiki_pages.write().await;

    let idx = pages.iter().position(|p| p.id == id).ok_or("Page not found")?;

    // Slug conflict check (exclude self)
    if let Some(ref new_slug) = req.slug {
        if pages
            .iter()
            .enumerate()
            .any(|(i, p)| i != idx && &p.slug == new_slug)
        {
            return Err(format!("Slug '{}' is already in use", new_slug));
        }
    }

    let now = Utc::now();
    let page = &mut pages[idx];
    let new_version = page.current_version + 1;

    if let Some(v) = req.title.clone() {
        page.title = v;
    }
    if let Some(v) = req.slug {
        page.slug = v;
    }
    if let Some(v) = req.content.clone() {
        page.content = v;
    }
    if let Some(v) = req.parent_id {
        page.parent_id = Some(v);
    }
    if let Some(v) = req.display_order {
        page.display_order = v;
    }
    page.current_version = new_version;
    page.updated_at = now;

    let snapshot = page.clone();
    drop(pages);

    // Record new version
    let mut versions = state.wiki_versions.write().await;
    versions.push(WikiVersion {
        id: Uuid::new_v4().to_string(),
        page_id: id.to_string(),
        version: new_version,
        title: snapshot.title.clone(),
        content: snapshot.content.clone(),
        change_summary: req
            .change_summary
            .unwrap_or_else(|| "Content updated".to_string()),
        editor_id: req.editor_id.unwrap_or_else(|| "anonymous".to_string()),
        editor_name: req.editor_name.unwrap_or_else(|| "Anonymous".to_string()),
        created_at: now,
    });

    Ok(snapshot)
}

pub async fn delete_page(state: &Arc<AppState>, id: &str) -> Result<(), String> {
    let mut pages = state.wiki_pages.write().await;
    let before = pages.len();
    pages.retain(|p| p.id != id);
    if pages.len() == before {
        return Err("Page not found".to_string());
    }

    // Delete child pages too
    pages.retain(|p| p.parent_id.as_deref() != Some(id));

    drop(pages);

    // Delete versions
    let mut versions = state.wiki_versions.write().await;
    versions.retain(|v| v.page_id != id);

    Ok(())
}

pub async fn publish_page(state: &Arc<AppState>, id: &str) -> Result<WikiPage, String> {
    let mut pages = state.wiki_pages.write().await;
    let page = pages.iter_mut().find(|p| p.id == id).ok_or("Page not found")?;

    let now = Utc::now();
    page.status = WikiPageStatus::Published;
    page.published_at = Some(now);
    page.updated_at = now;

    Ok(page.clone())
}

pub async fn unpublish_page(state: &Arc<AppState>, id: &str) -> Result<WikiPage, String> {
    let mut pages = state.wiki_pages.write().await;
    let page = pages.iter_mut().find(|p| p.id == id).ok_or("Page not found")?;

    let now = Utc::now();
    page.status = WikiPageStatus::Draft;
    page.updated_at = now;

    Ok(page.clone())
}

pub async fn reorder_page(
    state: &Arc<AppState>,
    id: &str,
    req: ReorderWikiPageRequest,
) -> Result<WikiPage, String> {
    let mut pages = state.wiki_pages.write().await;
    let page = pages.iter_mut().find(|p| p.id == id).ok_or("Page not found")?;
    page.display_order = req.display_order;
    page.updated_at = Utc::now();
    Ok(page.clone())
}

// ─── Versions ─────────────────────────────────────────────────────────────────

pub async fn get_versions(state: &Arc<AppState>, page_id: &str) -> Vec<WikiVersion> {
    let versions = state.wiki_versions.read().await;
    let mut result: Vec<WikiVersion> = versions
        .iter()
        .filter(|v| v.page_id == page_id)
        .cloned()
        .collect();
    result.sort_by(|a, b| b.version.cmp(&a.version));
    result
}

pub async fn get_version(
    state: &Arc<AppState>,
    page_id: &str,
    version: i32,
) -> Option<WikiVersion> {
    let versions = state.wiki_versions.read().await;
    versions
        .iter()
        .find(|v| v.page_id == page_id && v.version == version)
        .cloned()
}

// ─── Search ───────────────────────────────────────────────────────────────────

pub async fn search_pages(state: &Arc<AppState>, query: &str) -> Vec<WikiSearchResult> {
    let pages = state.wiki_pages.read().await;
    let q = query.to_lowercase();

    pages
        .iter()
        .filter(|p| {
            p.status == WikiPageStatus::Published
                && (p.title.to_lowercase().contains(&q)
                    || p.content.to_lowercase().contains(&q)
                    || p.slug.to_lowercase().contains(&q))
        })
        .map(|p| {
            // Strip HTML tags for excerpt
            let plain = p.content.replace(|c: char| c == '<', " <");
            let plain = strip_html(&plain);
            let excerpt: String = plain.chars().take(200).collect();
            let excerpt = if plain.len() > 200 {
                format!("{}…", excerpt)
            } else {
                excerpt
            };

            WikiSearchResult {
                id: p.id.clone(),
                title: p.title.clone(),
                slug: p.slug.clone(),
                excerpt,
                status: p.status.clone(),
                author_name: p.author_name.clone(),
                updated_at: p.updated_at,
            }
        })
        .collect()
}

fn strip_html(input: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for ch in input.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    // collapse whitespace
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
