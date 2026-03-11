use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    controllers::forum_controller::*,
};

pub fn forum_router() -> Router<Arc<AppState>> {
    Router::new()
        // ── Categories ────────────────────────────────────────────────────
        .route("/categories", get(list_categories).post(create_category))
        .route(
            "/categories/:id",
            get(get_category).put(update_category).delete(delete_category),
        )
        // ── Tags ──────────────────────────────────────────────────────────
        .route("/tags", get(list_tags).post(create_tag))
        .route("/tags/:id", delete(delete_tag))
        // ── Topics ────────────────────────────────────────────────────────
        .route("/topics", get(list_topics).post(create_topic))
        .route(
            "/topics/:id",
            get(get_topic).put(update_topic).delete(delete_topic),
        )
        .route("/topics/:id/pin", patch(pin_topic))
        .route("/topics/:id/unpin", patch(unpin_topic))
        .route("/topics/:id/lock", patch(lock_topic))
        .route("/topics/:id/unlock", patch(unlock_topic))
        .route("/topics/:id/hide", patch(hide_topic))
        .route("/topics/:id/unhide", patch(unhide_topic))
        // ── Replies ───────────────────────────────────────────────────────
        .route(
            "/topics/:id/replies",
            get(list_replies).post(create_reply),
        )
        .route(
            "/replies/:id",
            put(update_reply).delete(delete_reply),
        )
        .route("/replies/:id/solution", patch(mark_solution))
        .route("/replies/:id/unsolution", patch(unmark_solution))
        .route("/replies/:id/hide", patch(hide_reply))
        .route("/replies/:id/unhide", patch(unhide_reply))
        // ── Reactions ─────────────────────────────────────────────────────
        .route("/reactions", post(add_reaction).delete(remove_reaction))
        .route("/topics/:id/reactions", get(get_topic_reactions))
        .route("/replies/:id/reactions", get(get_reply_reactions))
        // ── Bookmarks ─────────────────────────────────────────────────────
        .route("/bookmarks", get(list_bookmarks).post(add_bookmark))
        .route("/bookmarks/:topic_id", delete(remove_bookmark))
        // ── Reports ───────────────────────────────────────────────────────
        .route("/reports", post(create_report))
        // ── Moderation ────────────────────────────────────────────────────
        .route("/moderation/reports", get(list_reports))
        .route("/moderation/reports/:id/resolve", patch(resolve_report))
        .route("/moderation/reports/:id/dismiss", patch(dismiss_report))
        .route("/moderation/logs", get(list_mod_logs))
}
