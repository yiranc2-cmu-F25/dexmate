use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};
use std::sync::Arc;

use crate::{app_state::AppState, controllers::software_controller::*};

pub fn software_router() -> Router<Arc<AppState>> {
    Router::new()
        // Categories
        .route("/categories", get(list_categories))
        // Packages
        .route("/packages", get(list_packages).post(create_package))
        .route(
            "/packages/:slug",
            get(get_package).put(update_package).delete(delete_package),
        )
        .route("/packages/:id/featured/:featured", patch(set_featured))
        // Versions
        .route(
            "/packages/:slug/versions",
            get(list_versions).post(create_version),
        )
        .route("/packages/:slug/versions/:version", get(get_version))
        .route(
            "/packages/:slug/versions/:version/download",
            post(record_download),
        )
        // Reviews
        .route(
            "/packages/:slug/reviews",
            get(list_reviews).post(create_review),
        )
        .route(
            "/packages/:slug/reviews/:review_id",
            put(update_review).delete(delete_review),
        )
}
