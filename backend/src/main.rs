use axum::Router;
use chrono::Utc;
use std::sync::Arc;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod app_state;
mod controllers;
mod middleware;
mod models;
mod routes;
mod services;
mod utils;

use app_state::{AppConfig, AppState};
use models::{
    forum::{
        Bookmark, Category, Reaction, ReactionTarget, Reply, Report, ReportStatus, ReportTarget,
        Tag, Topic,
    },
    software::{Package, PackageReview, PackageVersion, Platform, PlatformRelease},
    user::{Role, User},
};
use routes::{
    auth_routes::auth_router,
    forum_routes::forum_router,
    robot_routes::robot_router,
    software_routes::software_router,
    wiki_routes::wiki_router,
};
use services::wiki_service::seed_wiki_data;

#[tokio::main]
async fn main() {
    // Load .env file if present (silently ignore if missing)
    let _ = dotenvy::dotenv();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "dexmate_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    let port = config.server_port;
    let frontend_url = config.frontend_url.clone();

    let state = Arc::new(AppState::new(config));

    // Seed a mock admin user so tests work without real WorkOS credentials
    seed_mock_admin(&state).await;

    // Configure CORS to allow the frontend origin
    let cors = CorsLayer::new()
        .allow_origin(
            frontend_url
                .parse::<axum::http::HeaderValue>()
                .unwrap_or(axum::http::HeaderValue::from_static("http://localhost:5173")),
        )
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::AUTHORIZATION,
            axum::http::header::CONTENT_TYPE,
            axum::http::header::ACCEPT,
            axum::http::HeaderName::from_static("x-user-id"),
            axum::http::HeaderName::from_static("x-user-name"),
            axum::http::HeaderName::from_static("x-user-role"),
        ])
        .allow_credentials(true);

    seed_forum_data(&state).await;
    seed_wiki_data(&state).await;
    seed_software_data(&state).await;
    seed_robot_data(&state).await;

    let app = Router::new()
        .nest("/api/auth", auth_router())
        .nest("/api/forum", forum_router())
        .nest("/api/wiki", wiki_router())
        .nest("/api/software", software_router())
        .nest("/api/robots", robot_router())
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let bind_addr = format!("0.0.0.0:{}", port);
    tracing::info!("DexMate backend listening on {}", bind_addr);

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server error");
}

async fn seed_forum_data(state: &Arc<AppState>) {
    use chrono::Duration;

    let now = Utc::now();

    // ── Categories ────────────────────────────────────────────────────────
    let cat_general = Category {
        id: "cat-general".to_string(),
        name: "General Discussion".to_string(),
        slug: "general".to_string(),
        description: "Chat about anything DexMate related".to_string(),
        color: "#6366f1".to_string(),
        icon: "💬".to_string(),
        display_order: 0,
        created_at: now,
        updated_at: now,
    };
    let cat_announce = Category {
        id: "cat-announce".to_string(),
        name: "Announcements".to_string(),
        slug: "announcements".to_string(),
        description: "Official product announcements and updates".to_string(),
        color: "#f59e0b".to_string(),
        icon: "📢".to_string(),
        display_order: 1,
        created_at: now,
        updated_at: now,
    };
    let cat_tech = Category {
        id: "cat-tech".to_string(),
        name: "Technical Help".to_string(),
        slug: "technical-help".to_string(),
        description: "Ask questions about hardware, firmware, and software".to_string(),
        color: "#10b981".to_string(),
        icon: "🔧".to_string(),
        display_order: 2,
        created_at: now,
        updated_at: now,
    };
    let cat_offtopic = Category {
        id: "cat-offtopic".to_string(),
        name: "Off Topic".to_string(),
        slug: "off-topic".to_string(),
        description: "Non-robot talk — anything goes here".to_string(),
        color: "#ec4899".to_string(),
        icon: "🎉".to_string(),
        display_order: 3,
        created_at: now,
        updated_at: now,
    };

    *state.forum_categories.write().await = vec![
        cat_general.clone(),
        cat_announce.clone(),
        cat_tech.clone(),
        cat_offtopic.clone(),
    ];

    // ── Tags ─────────────────────────────────────────────────────────────
    let tags = vec![
        Tag { id: "tag-rust".to_string(), name: "Rust".to_string(), slug: "rust".to_string(), created_at: now },
        Tag { id: "tag-python".to_string(), name: "Python".to_string(), slug: "python".to_string(), created_at: now },
        Tag { id: "tag-robotics".to_string(), name: "Robotics".to_string(), slug: "robotics".to_string(), created_at: now },
        Tag { id: "tag-beginner".to_string(), name: "Beginner".to_string(), slug: "beginner".to_string(), created_at: now },
        Tag { id: "tag-firmware".to_string(), name: "Firmware".to_string(), slug: "firmware".to_string(), created_at: now },
        Tag { id: "tag-sdk".to_string(), name: "SDK".to_string(), slug: "sdk".to_string(), created_at: now },
    ];
    *state.forum_tags.write().await = tags;

    // ── Topics ────────────────────────────────────────────────────────────
    let topic1 = Topic {
        id: "topic-1".to_string(),
        category_id: cat_announce.id.clone(),
        author_id: "mock-admin-id".to_string(),
        author_name: "Admin User".to_string(),
        title: "Welcome to DexMate Community Forum!".to_string(),
        content: "<h2>Welcome!</h2><p>We're excited to launch the DexMate community forum. This is your space to ask questions, share projects, and connect with other robotics enthusiasts.</p><p>Please read our <strong>community guidelines</strong> before posting.</p>".to_string(),
        tags: vec!["tag-robotics".to_string()],
        is_pinned: true,
        is_locked: false,
        is_hidden: false,
        view_count: 342,
        created_at: now - Duration::days(30),
        updated_at: now - Duration::days(30),
    };
    let topic2 = Topic {
        id: "topic-2".to_string(),
        category_id: cat_tech.id.clone(),
        author_id: "user-alice".to_string(),
        author_name: "Alice Chen".to_string(),
        title: "How do I update firmware on DexBot v2?".to_string(),
        content: "<p>Hi everyone! I just received my DexBot v2 and I'm trying to update the firmware. The documentation mentions a CLI tool but I can't find the download link.</p><p>Can anyone point me in the right direction? I'm on macOS.</p>".to_string(),
        tags: vec!["tag-firmware".to_string(), "tag-beginner".to_string()],
        is_pinned: false,
        is_locked: false,
        is_hidden: false,
        view_count: 87,
        created_at: now - Duration::days(5),
        updated_at: now - Duration::days(4),
    };
    let topic3 = Topic {
        id: "topic-3".to_string(),
        category_id: cat_tech.id.clone(),
        author_id: "user-bob".to_string(),
        author_name: "Bob Martinez".to_string(),
        title: "Python SDK: controlling arm joints programmatically".to_string(),
        content: "<p>I've been experimenting with the Python SDK to control the arm joints. Here's a minimal example that works for me:</p><pre><code>from dexmate import Robot\n\nrobot = Robot.connect('192.168.1.50')\nrobot.arm.set_joint_angles([0, 45, -30, 0, 0, 0])\n</code></pre><p>Happy to answer questions if anyone needs help getting started!</p>".to_string(),
        tags: vec!["tag-python".to_string(), "tag-sdk".to_string(), "tag-robotics".to_string()],
        is_pinned: false,
        is_locked: false,
        is_hidden: false,
        view_count: 213,
        created_at: now - Duration::days(12),
        updated_at: now - Duration::days(10),
    };
    let topic4 = Topic {
        id: "topic-4".to_string(),
        category_id: cat_general.id.clone(),
        author_id: "user-carol".to_string(),
        author_name: "Carol Wang".to_string(),
        title: "Share your DexBot project setups!".to_string(),
        content: "<p>I'd love to see what everyone is building with their DexBots. Post photos, videos, or descriptions of your setups here!</p><p>I'll start: I'm using mine for automated greenhouse monitoring — it patrols the rows and uses a camera to detect plant diseases early.</p>".to_string(),
        tags: vec!["tag-robotics".to_string()],
        is_pinned: false,
        is_locked: false,
        is_hidden: false,
        view_count: 156,
        created_at: now - Duration::days(7),
        updated_at: now - Duration::days(7),
    };
    let topic5 = Topic {
        id: "topic-5".to_string(),
        category_id: cat_tech.id.clone(),
        author_id: "user-dave".to_string(),
        author_name: "Dave Kim".to_string(),
        title: "Rust SDK: async task scheduling for multi-robot coordination".to_string(),
        content: "<p>Building a multi-robot coordination system using the Rust SDK and Tokio. The challenge is synchronizing tasks across robots without a central bottleneck.</p><p>My current approach uses a shared task queue via a broadcast channel. Would love feedback from anyone who has tackled similar problems.</p>".to_string(),
        tags: vec!["tag-rust".to_string(), "tag-sdk".to_string()],
        is_pinned: false,
        is_locked: false,
        is_hidden: false,
        view_count: 64,
        created_at: now - Duration::days(2),
        updated_at: now - Duration::days(2),
    };

    *state.forum_topics.write().await = vec![
        topic1.clone(),
        topic2.clone(),
        topic3.clone(),
        topic4.clone(),
        topic5.clone(),
    ];

    // ── Replies ───────────────────────────────────────────────────────────
    let replies = vec![
        Reply {
            id: "reply-1".to_string(),
            topic_id: "topic-2".to_string(),
            parent_reply_id: None,
            author_id: "user-bob".to_string(),
            author_name: "Bob Martinez".to_string(),
            content: "<p>You can download the CLI from the <a href='#'>DexMate downloads page</a>. After installing, run <code>dexmate-cli firmware update --device auto</code> and it will detect your DexBot automatically.</p>".to_string(),
            is_solution: true,
            is_hidden: false,
            created_at: now - Duration::days(4),
            updated_at: now - Duration::days(4),
        },
        Reply {
            id: "reply-2".to_string(),
            topic_id: "topic-2".to_string(),
            parent_reply_id: None,
            author_id: "mock-admin-id".to_string(),
            author_name: "Admin User".to_string(),
            content: "<p>Also make sure your DexBot is connected via USB first before running the update command. The wireless update feature is coming in v2.3!</p>".to_string(),
            is_solution: false,
            is_hidden: false,
            created_at: now - Duration::days(3),
            updated_at: now - Duration::days(3),
        },
        Reply {
            id: "reply-3".to_string(),
            topic_id: "topic-3".to_string(),
            parent_reply_id: None,
            author_id: "user-carol".to_string(),
            author_name: "Carol Wang".to_string(),
            content: "<p>Thanks for sharing! Does this work with the DexBot v1 as well? I'm still on the older model.</p>".to_string(),
            is_solution: false,
            is_hidden: false,
            created_at: now - Duration::days(10),
            updated_at: now - Duration::days(10),
        },
        Reply {
            id: "reply-4".to_string(),
            topic_id: "topic-3".to_string(),
            parent_reply_id: Some("reply-3".to_string()),
            author_id: "user-bob".to_string(),
            author_name: "Bob Martinez".to_string(),
            content: "<p>Yes! The SDK is backwards-compatible. Just make sure you're on Python SDK version ≥ 1.4.0. You can check with <code>pip show dexmate-sdk</code>.</p>".to_string(),
            is_solution: false,
            is_hidden: false,
            created_at: now - Duration::days(9),
            updated_at: now - Duration::days(9),
        },
        Reply {
            id: "reply-5".to_string(),
            topic_id: "topic-4".to_string(),
            parent_reply_id: None,
            author_id: "user-dave".to_string(),
            author_name: "Dave Kim".to_string(),
            content: "<p>Mine is doing precision assembly in a small electronics workshop. I'm using it to solder through-hole components — saved me hours of repetitive work!</p>".to_string(),
            is_solution: false,
            is_hidden: false,
            created_at: now - Duration::days(6),
            updated_at: now - Duration::days(6),
        },
        Reply {
            id: "reply-6".to_string(),
            topic_id: "topic-5".to_string(),
            parent_reply_id: None,
            author_id: "user-alice".to_string(),
            author_name: "Alice Chen".to_string(),
            content: "<p>Have you considered using a work-stealing task queue? Tokio's own scheduler uses this and it handles load imbalance really well across multiple workers.</p>".to_string(),
            is_solution: false,
            is_hidden: false,
            created_at: now - Duration::days(1),
            updated_at: now - Duration::days(1),
        },
    ];
    *state.forum_replies.write().await = replies;

    // ── Reactions ─────────────────────────────────────────────────────────
    let reactions = vec![
        Reaction { id: "rxn-1".to_string(), target_type: ReactionTarget::Topic, target_id: "topic-1".to_string(), user_id: "user-alice".to_string(), emoji: "👍".to_string(), created_at: now - Duration::days(29) },
        Reaction { id: "rxn-2".to_string(), target_type: ReactionTarget::Topic, target_id: "topic-1".to_string(), user_id: "user-bob".to_string(), emoji: "👍".to_string(), created_at: now - Duration::days(28) },
        Reaction { id: "rxn-3".to_string(), target_type: ReactionTarget::Topic, target_id: "topic-1".to_string(), user_id: "user-carol".to_string(), emoji: "🎉".to_string(), created_at: now - Duration::days(27) },
        Reaction { id: "rxn-4".to_string(), target_type: ReactionTarget::Topic, target_id: "topic-3".to_string(), user_id: "user-alice".to_string(), emoji: "❤️".to_string(), created_at: now - Duration::days(11) },
        Reaction { id: "rxn-5".to_string(), target_type: ReactionTarget::Topic, target_id: "topic-3".to_string(), user_id: "user-dave".to_string(), emoji: "👍".to_string(), created_at: now - Duration::days(11) },
        Reaction { id: "rxn-6".to_string(), target_type: ReactionTarget::Reply, target_id: "reply-1".to_string(), user_id: "user-alice".to_string(), emoji: "🙏".to_string(), created_at: now - Duration::days(4) },
        Reaction { id: "rxn-7".to_string(), target_type: ReactionTarget::Reply, target_id: "reply-1".to_string(), user_id: "user-carol".to_string(), emoji: "🙏".to_string(), created_at: now - Duration::days(3) },
    ];
    *state.forum_reactions.write().await = reactions;

    // ── Bookmarks ─────────────────────────────────────────────────────────
    let bookmarks = vec![
        Bookmark { id: "bm-1".to_string(), user_id: "mock-admin-id".to_string(), topic_id: "topic-3".to_string(), created_at: now - Duration::days(10) },
        Bookmark { id: "bm-2".to_string(), user_id: "mock-admin-id".to_string(), topic_id: "topic-5".to_string(), created_at: now - Duration::days(1) },
    ];
    *state.forum_bookmarks.write().await = bookmarks;

    // ── Reports ───────────────────────────────────────────────────────────
    let reports = vec![
        Report {
            id: "report-1".to_string(),
            reporter_id: "user-carol".to_string(),
            target_type: ReportTarget::Topic,
            target_id: "topic-4".to_string(),
            reason: "spam".to_string(),
            description: "This post contains repeated promotional links.".to_string(),
            status: ReportStatus::Pending,
            moderator_id: None,
            moderator_note: None,
            created_at: now - Duration::days(1),
            resolved_at: None,
        },
    ];
    *state.forum_reports.write().await = reports;

    tracing::info!("Seeded forum mock data: 4 categories, 6 tags, 5 topics, 6 replies");
}

async fn seed_software_data(state: &Arc<AppState>) {
    use chrono::Duration;
    let now = Utc::now();

    *state.software_categories.write().await = vec![
        "SDK".to_string(),
        "CLI Tools".to_string(),
        "Simulation".to_string(),
        "Visualization".to_string(),
        "Firmware".to_string(),
        "Libraries".to_string(),
    ];

    let pkg_sdk = Package {
        id: "pkg-dexmate-sdk".to_string(),
        name: "DexMate Python SDK".to_string(),
        slug: "dexmate-python-sdk".to_string(),
        description: "Official Python SDK for controlling DexMate robots programmatically.".to_string(),
        long_description: "<p>The <strong>DexMate Python SDK</strong> gives you full programmatic access to every robot capability: joint control, sensor reads, camera feeds, and event streaming.</p>".to_string(),
        category: "SDK".to_string(),
        tags: vec!["python".to_string(), "sdk".to_string(), "robotics".to_string()],
        icon: "🐍".to_string(),
        repository_url: Some("https://github.com/dexmate/dexmate-python-sdk".to_string()),
        website_url: Some("https://docs.dexmate.ai/sdk/python".to_string()),
        author_id: "mock-admin-id".to_string(),
        author_name: "DexMate Team".to_string(),
        is_featured: true,
        total_downloads: 12480,
        latest_version: Some("2.1.0".to_string()),
        avg_rating: 4.7,
        review_count: 3,
        created_at: now - Duration::days(180),
        updated_at: now - Duration::days(3),
    };
    let pkg_cli = Package {
        id: "pkg-dexmate-cli".to_string(),
        name: "DexMate CLI".to_string(),
        slug: "dexmate-cli".to_string(),
        description: "Command-line tool for firmware updates, diagnostics, and device management.".to_string(),
        long_description: "<p>The <strong>DexMate CLI</strong> is your one-stop terminal tool for everything device-related.</p>".to_string(),
        category: "CLI Tools".to_string(),
        tags: vec!["cli".to_string(), "firmware".to_string(), "devops".to_string()],
        icon: "⚡".to_string(),
        repository_url: Some("https://github.com/dexmate/dexmate-cli".to_string()),
        website_url: None,
        author_id: "mock-admin-id".to_string(),
        author_name: "DexMate Team".to_string(),
        is_featured: true,
        total_downloads: 9312,
        latest_version: Some("1.4.2".to_string()),
        avg_rating: 4.5,
        review_count: 2,
        created_at: now - Duration::days(120),
        updated_at: now - Duration::days(10),
    };
    let pkg_sim = Package {
        id: "pkg-dexsim".to_string(),
        name: "DexSim".to_string(),
        slug: "dexsim".to_string(),
        description: "Physics-accurate robot simulator for testing control algorithms offline.".to_string(),
        long_description: "<p><strong>DexSim</strong> runs a full physics simulation of DexMate robots using MuJoCo under the hood.</p>".to_string(),
        category: "Simulation".to_string(),
        tags: vec!["simulation".to_string(), "mujoco".to_string(), "python".to_string()],
        icon: "🤖".to_string(),
        repository_url: Some("https://github.com/dexmate/dexsim".to_string()),
        website_url: Some("https://sim.dexmate.ai".to_string()),
        author_id: "user-alice".to_string(),
        author_name: "Alice Chen".to_string(),
        is_featured: false,
        total_downloads: 3742,
        latest_version: Some("0.9.1".to_string()),
        avg_rating: 4.2,
        review_count: 1,
        created_at: now - Duration::days(60),
        updated_at: now - Duration::days(20),
    };
    let pkg_rust_sdk = Package {
        id: "pkg-dexmate-rs".to_string(),
        name: "DexMate Rust SDK".to_string(),
        slug: "dexmate-rust-sdk".to_string(),
        description: "High-performance async Rust SDK for latency-sensitive robot control.".to_string(),
        long_description: "<p>The <strong>DexMate Rust SDK</strong> is built for teams that need deterministic latency and zero-copy message passing.</p>".to_string(),
        category: "SDK".to_string(),
        tags: vec!["rust".to_string(), "sdk".to_string(), "async".to_string()],
        icon: "🦀".to_string(),
        repository_url: Some("https://github.com/dexmate/dexmate-rs".to_string()),
        website_url: None,
        author_id: "user-dave".to_string(),
        author_name: "Dave Kim".to_string(),
        is_featured: false,
        total_downloads: 1876,
        latest_version: Some("0.3.0".to_string()),
        avg_rating: 0.0,
        review_count: 0,
        created_at: now - Duration::days(30),
        updated_at: now - Duration::days(5),
    };
    *state.software_packages.write().await =
        vec![pkg_sdk, pkg_cli, pkg_sim, pkg_rust_sdk];

    *state.software_versions.write().await = vec![
        PackageVersion {
            id: "ver-sdk-210".to_string(),
            package_id: "pkg-dexmate-sdk".to_string(),
            version: "2.1.0".to_string(),
            changelog: "Added async streaming API. Improved trajectory planner. Dropped Python 3.8.".to_string(),
            platforms: vec![
                PlatformRelease { platform: Platform::Windows, download_url: "https://releases.dexmate.ai/python-sdk/2.1.0/win.whl".to_string(), file_size: 2_450_000, checksum: "a3f1c9d8e2b74610".to_string(), download_count: 4120 },
                PlatformRelease { platform: Platform::MacOS,   download_url: "https://releases.dexmate.ai/python-sdk/2.1.0/macos.whl".to_string(), file_size: 2_380_000, checksum: "b4d2e0f9a1c85721".to_string(), download_count: 5210 },
                PlatformRelease { platform: Platform::Linux,   download_url: "https://releases.dexmate.ai/python-sdk/2.1.0/linux.whl".to_string(), file_size: 2_290_000, checksum: "c5e3f1a0b2d96832".to_string(), download_count: 3150 },
            ],
            is_stable: true,
            download_count: 12480,
            created_at: now - Duration::days(3),
        },
        PackageVersion {
            id: "ver-sdk-200".to_string(),
            package_id: "pkg-dexmate-sdk".to_string(),
            version: "2.0.0".to_string(),
            changelog: "Major rewrite with async-first API. Breaking changes from 1.x.".to_string(),
            platforms: vec![
                PlatformRelease { platform: Platform::Windows, download_url: "https://releases.dexmate.ai/python-sdk/2.0.0/win.whl".to_string(), file_size: 2_100_000, checksum: "d6f4g2b1c3e07943".to_string(), download_count: 0 },
                PlatformRelease { platform: Platform::MacOS,   download_url: "https://releases.dexmate.ai/python-sdk/2.0.0/macos.whl".to_string(), file_size: 2_050_000, checksum: "e7g5h3c2d4f18054".to_string(), download_count: 0 },
                PlatformRelease { platform: Platform::Linux,   download_url: "https://releases.dexmate.ai/python-sdk/2.0.0/linux.whl".to_string(), file_size: 1_980_000, checksum: "f8h6i4d3e5g29165".to_string(), download_count: 0 },
            ],
            is_stable: true,
            download_count: 0,
            created_at: now - Duration::days(45),
        },
        PackageVersion {
            id: "ver-cli-142".to_string(),
            package_id: "pkg-dexmate-cli".to_string(),
            version: "1.4.2".to_string(),
            changelog: "Fixed firmware flash hang on Windows 11. Added `logs --follow`. Improved auto-device detection.".to_string(),
            platforms: vec![
                PlatformRelease { platform: Platform::Windows, download_url: "https://releases.dexmate.ai/cli/1.4.2/win.exe".to_string(), file_size: 18_500_000, checksum: "a1b2c3d4e5f67890".to_string(), download_count: 3800 },
                PlatformRelease { platform: Platform::MacOS,   download_url: "https://releases.dexmate.ai/cli/1.4.2/macos".to_string(), file_size: 16_200_000, checksum: "b2c3d4e5f6789012".to_string(), download_count: 3512 },
                PlatformRelease { platform: Platform::Linux,   download_url: "https://releases.dexmate.ai/cli/1.4.2/linux".to_string(), file_size: 15_800_000, checksum: "c3d4e5f678901234".to_string(), download_count: 2000 },
            ],
            is_stable: true,
            download_count: 9312,
            created_at: now - Duration::days(10),
        },
        PackageVersion {
            id: "ver-sim-091".to_string(),
            package_id: "pkg-dexsim".to_string(),
            version: "0.9.1".to_string(),
            changelog: "Fixed collision mesh loading bug. Added headless rendering backend.".to_string(),
            platforms: vec![
                PlatformRelease { platform: Platform::Windows, download_url: "https://releases.dexmate.ai/dexsim/0.9.1/win.zip".to_string(), file_size: 142_000_000, checksum: "d4e5f67890123456".to_string(), download_count: 1200 },
                PlatformRelease { platform: Platform::MacOS,   download_url: "https://releases.dexmate.ai/dexsim/0.9.1/macos.dmg".to_string(), file_size: 138_000_000, checksum: "e5f6789012345678".to_string(), download_count: 1542 },
                PlatformRelease { platform: Platform::Linux,   download_url: "https://releases.dexmate.ai/dexsim/0.9.1/linux.tar.gz".to_string(), file_size: 130_000_000, checksum: "f678901234567890".to_string(), download_count: 1000 },
            ],
            is_stable: false,
            download_count: 3742,
            created_at: now - Duration::days(20),
        },
        PackageVersion {
            id: "ver-rs-030".to_string(),
            package_id: "pkg-dexmate-rs".to_string(),
            version: "0.3.0".to_string(),
            changelog: "Added `Robot::stream_joints()` async iterator. Fixed TLS on Linux. Bumped tokio to 1.36.".to_string(),
            platforms: vec![
                PlatformRelease { platform: Platform::Linux,   download_url: "https://crates.io/crates/dexmate-sdk/0.3.0".to_string(), file_size: 0, checksum: "g789012345678901".to_string(), download_count: 876 },
                PlatformRelease { platform: Platform::MacOS,   download_url: "https://crates.io/crates/dexmate-sdk/0.3.0".to_string(), file_size: 0, checksum: "g789012345678901".to_string(), download_count: 700 },
                PlatformRelease { platform: Platform::Windows, download_url: "https://crates.io/crates/dexmate-sdk/0.3.0".to_string(), file_size: 0, checksum: "g789012345678901".to_string(), download_count: 300 },
            ],
            is_stable: false,
            download_count: 1876,
            created_at: now - Duration::days(5),
        },
    ];

    *state.software_reviews.write().await = vec![
        PackageReview { id: "rev-1".to_string(), package_id: "pkg-dexmate-sdk".to_string(), author_id: "user-alice".to_string(), author_name: "Alice Chen".to_string(), rating: 5, title: "Best robotics SDK I've used".to_string(), body: "The async streaming API is incredibly smooth. Documentation is excellent.".to_string(), created_at: now - Duration::days(2), updated_at: now - Duration::days(2) },
        PackageReview { id: "rev-2".to_string(), package_id: "pkg-dexmate-sdk".to_string(), author_id: "user-bob".to_string(), author_name: "Bob Martinez".to_string(), rating: 5, title: "Solid and well-maintained".to_string(), body: "Team is responsive on GitHub. Version 2.x breaking changes were painful but the new API is cleaner.".to_string(), created_at: now - Duration::days(5), updated_at: now - Duration::days(5) },
        PackageReview { id: "rev-3".to_string(), package_id: "pkg-dexmate-sdk".to_string(), author_id: "user-carol".to_string(), author_name: "Carol Wang".to_string(), rating: 4, title: "Great SDK, missing a few edge-case docs".to_string(), body: "Works great for most scenarios. Docked one star because multi-robot sync docs are sparse.".to_string(), created_at: now - Duration::days(10), updated_at: now - Duration::days(10) },
        PackageReview { id: "rev-4".to_string(), package_id: "pkg-dexmate-cli".to_string(), author_id: "user-dave".to_string(), author_name: "Dave Kim".to_string(), rating: 5, title: "Indispensable for firmware work".to_string(), body: "Auto-device detection just works. `logs --follow` is a game changer.".to_string(), created_at: now - Duration::days(8), updated_at: now - Duration::days(8) },
        PackageReview { id: "rev-5".to_string(), package_id: "pkg-dexmate-cli".to_string(), author_id: "user-alice".to_string(), author_name: "Alice Chen".to_string(), rating: 4, title: "Good, Windows detection was flaky".to_string(), body: "Fixed in 1.4.2. Running the latest and it works great now.".to_string(), created_at: now - Duration::days(6), updated_at: now - Duration::days(6) },
        PackageReview { id: "rev-6".to_string(), package_id: "pkg-dexsim".to_string(), author_id: "user-bob".to_string(), author_name: "Bob Martinez".to_string(), rating: 4, title: "Great concept, still maturing".to_string(), body: "Physics fidelity is impressive for a beta. Headless mode for CI is a killer feature.".to_string(), created_at: now - Duration::days(15), updated_at: now - Duration::days(15) },
    ];

    tracing::info!("Seeded software hub: 4 packages, 5 versions, 6 reviews");
}

async fn seed_mock_admin(state: &Arc<AppState>) {
    let mut users = state.users.write().await;

    // Only seed if no users exist yet
    if users.is_empty() {
        let admin = User {
            id: uuid::Uuid::new_v4().to_string(),
            workos_id: "mock_admin".to_string(),
            email: "admin@dexmate.io".to_string(),
            first_name: "Admin".to_string(),
            last_name: "User".to_string(),
            role: Role::Admin,
            mfa_enabled: false,
            totp_secret: None,
            created_at: Utc::now(),
        };

        tracing::info!(
            "Seeded mock admin user: {} ({})",
            admin.email,
            admin.id
        );
        users.push(admin);
    }
}

async fn seed_robot_data(state: &Arc<AppState>) {
    use chrono::Duration;
    use models::robot::{ConnectionStatus, PermissionSubjectType, Robot, RobotApiKey, RobotCertificate, RobotPermission};

    let now = Utc::now();

    // ── Robots ─────────────────────────────────────────────────────────────
    let robots = vec![
        Robot {
            id: "robot-1".to_string(),
            serial_number: "DEX-2024-0001".to_string(),
            name: "Alpha Unit".to_string(),
            model: "DexBot Pro v2".to_string(),
            firmware_version: "2.4.1".to_string(),
            ip_address: Some("192.168.1.101".to_string()),
            status: ConnectionStatus::Online,
            config: serde_json::json!({
                "max_speed": 1.5,
                "arm_dof": 6,
                "camera_enabled": true,
                "auto_return_on_idle": true
            }),
            owner_id: "mock-admin-id".to_string(),
            created_at: now - Duration::days(90),
            updated_at: now - Duration::minutes(5),
        },
        Robot {
            id: "robot-2".to_string(),
            serial_number: "DEX-2024-0002".to_string(),
            name: "Beta Unit".to_string(),
            model: "DexBot Pro v2".to_string(),
            firmware_version: "2.3.8".to_string(),
            ip_address: Some("192.168.1.102".to_string()),
            status: ConnectionStatus::Offline,
            config: serde_json::json!({
                "max_speed": 1.2,
                "arm_dof": 6,
                "camera_enabled": false,
                "auto_return_on_idle": false
            }),
            owner_id: "mock-admin-id".to_string(),
            created_at: now - Duration::days(60),
            updated_at: now - Duration::hours(3),
        },
        Robot {
            id: "robot-3".to_string(),
            serial_number: "DEX-2024-0003".to_string(),
            name: "Gamma Unit".to_string(),
            model: "DexBot Lite v1".to_string(),
            firmware_version: "1.9.2".to_string(),
            ip_address: None,
            status: ConnectionStatus::Error,
            config: serde_json::json!({
                "max_speed": 0.8,
                "arm_dof": 4,
                "camera_enabled": true,
                "auto_return_on_idle": true
            }),
            owner_id: "user-alice".to_string(),
            created_at: now - Duration::days(30),
            updated_at: now - Duration::hours(1),
        },
    ];
    *state.robots.write().await = robots;

    // ── API Keys ───────────────────────────────────────────────────────────
    let api_keys = vec![
        RobotApiKey {
            id: "key-1".to_string(),
            robot_id: "robot-1".to_string(),
            name: "Production Integration".to_string(),
            key: None,
            key_preview: "dex_••••••••a1b2".to_string(),
            expires_at: Some(now + Duration::days(180)),
            last_used_at: Some(now - Duration::hours(2)),
            created_at: now - Duration::days(30),
            revoked: false,
        },
        RobotApiKey {
            id: "key-2".to_string(),
            robot_id: "robot-1".to_string(),
            name: "CI/CD Pipeline".to_string(),
            key: None,
            key_preview: "dex_••••••••c3d4".to_string(),
            expires_at: None,
            last_used_at: Some(now - Duration::days(1)),
            created_at: now - Duration::days(60),
            revoked: false,
        },
        RobotApiKey {
            id: "key-3".to_string(),
            robot_id: "robot-2".to_string(),
            name: "Dev Testing".to_string(),
            key: None,
            key_preview: "dex_••••••••e5f6".to_string(),
            expires_at: Some(now + Duration::days(30)),
            last_used_at: None,
            created_at: now - Duration::days(7),
            revoked: false,
        },
    ];
    *state.robot_api_keys.write().await = api_keys;

    // ── Permissions ────────────────────────────────────────────────────────
    let permissions = vec![
        RobotPermission {
            id: "perm-1".to_string(),
            robot_id: "robot-1".to_string(),
            subject_type: PermissionSubjectType::User,
            subject_id: "user-alice".to_string(),
            subject_name: "Alice Chen".to_string(),
            granted_by: "mock-admin-id".to_string(),
            created_at: now - Duration::days(20),
        },
        RobotPermission {
            id: "perm-2".to_string(),
            robot_id: "robot-1".to_string(),
            subject_type: PermissionSubjectType::Group,
            subject_id: "group-robotics-team".to_string(),
            subject_name: "Robotics Team".to_string(),
            granted_by: "mock-admin-id".to_string(),
            created_at: now - Duration::days(15),
        },
        RobotPermission {
            id: "perm-3".to_string(),
            robot_id: "robot-2".to_string(),
            subject_type: PermissionSubjectType::User,
            subject_id: "user-bob".to_string(),
            subject_name: "Bob Martinez".to_string(),
            granted_by: "mock-admin-id".to_string(),
            created_at: now - Duration::days(10),
        },
    ];
    *state.robot_permissions.write().await = permissions;

    // ── Certificates ───────────────────────────────────────────────────────
    let certificates = vec![
        RobotCertificate {
            id: "cert-1".to_string(),
            robot_id: "robot-1".to_string(),
            serial: "SN-A1B2C3D4E5F6".to_string(),
            issued_at: now - Duration::days(180),
            expires_at: now + Duration::days(185),
            renewed_at: Some(now - Duration::days(180)),
            issuer: "DexMate CA".to_string(),
        },
        RobotCertificate {
            id: "cert-2".to_string(),
            robot_id: "robot-2".to_string(),
            serial: "SN-B2C3D4E5F6A1".to_string(),
            issued_at: now - Duration::days(300),
            expires_at: now + Duration::days(65),
            renewed_at: None,
            issuer: "DexMate CA".to_string(),
        },
        RobotCertificate {
            id: "cert-3".to_string(),
            robot_id: "robot-3".to_string(),
            serial: "SN-C3D4E5F6A1B2".to_string(),
            issued_at: now - Duration::days(350),
            expires_at: now + Duration::days(15),
            renewed_at: None,
            issuer: "DexMate CA".to_string(),
        },
    ];
    *state.robot_certificates.write().await = certificates;

    tracing::info!("Seeded robot mock data: 3 robots, 3 API keys, 3 permissions, 3 certificates");
}
