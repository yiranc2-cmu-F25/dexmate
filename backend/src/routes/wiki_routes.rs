use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;

use crate::{app_state::AppState, controllers::wiki_controller as ctrl};

pub fn wiki_router() -> Router<Arc<AppState>> {
    Router::new()
        // Search (before /:id so "search" isn't treated as an id)
        .route("/search", get(ctrl::search_pages))
        // Pages – collection + item
        .route("/pages", get(ctrl::list_pages).post(ctrl::create_page))
        .route(
            "/pages/:id",
            get(ctrl::get_page)
                .put(ctrl::update_page)
                .delete(ctrl::delete_page),
        )
        // Slug lookup
        .route("/pages/slug/:slug", get(ctrl::get_page_by_slug))
        // Publish workflow
        .route("/pages/:id/publish", post(ctrl::publish_page))
        .route("/pages/:id/unpublish", post(ctrl::unpublish_page))
        // Reorder
        .route("/pages/:id/reorder", put(ctrl::reorder_page))
        // Children
        .route("/pages/:id/children", get(ctrl::get_children))
        // Version history
        .route("/pages/:id/versions", get(ctrl::get_versions))
        .route("/pages/:id/versions/:version", get(ctrl::get_version))
}
