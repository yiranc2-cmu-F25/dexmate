use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    models::wiki::{
        CreateWikiPageRequest, ReorderWikiPageRequest, UpdateWikiPageRequest, WikiPageStatus,
        WikiSearchQuery,
    },
    services::wiki_service,
    utils::response::{ApiResponse, JsonResponse},
};

// ─── List pages ───────────────────────────────────────────────────────────────

pub async fn list_pages(
    State(state): State<Arc<AppState>>,
    Query(query): Query<WikiSearchQuery>,
) -> impl axum::response::IntoResponse {
    let pages = wiki_service::list_pages(&state, query.status).await;
    JsonResponse(StatusCode::OK, ApiResponse::success("Fetched wiki pages", pages))
}

// ─── Get by ID ────────────────────────────────────────────────────────────────

pub async fn get_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match wiki_service::get_page_by_id(&state, &id).await {
        Some(page) => JsonResponse(StatusCode::OK, ApiResponse::success("Page found", page)),
        None => JsonResponse(
            StatusCode::NOT_FOUND,
            ApiResponse::error("Page not found"),
        ),
    }
}

// ─── Get by slug ──────────────────────────────────────────────────────────────

pub async fn get_page_by_slug(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> impl axum::response::IntoResponse {
    match wiki_service::get_page_by_slug(&state, &slug).await {
        Some(page) => JsonResponse(StatusCode::OK, ApiResponse::success("Page found", page)),
        None => JsonResponse(
            StatusCode::NOT_FOUND,
            ApiResponse::error("Page not found"),
        ),
    }
}

// ─── Get children ─────────────────────────────────────────────────────────────

pub async fn get_children(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    let children = wiki_service::get_children(&state, &id).await;
    JsonResponse(
        StatusCode::OK,
        ApiResponse::success("Fetched child pages", children),
    )
}

// ─── Create ───────────────────────────────────────────────────────────────────

pub async fn create_page(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateWikiPageRequest>,
) -> impl axum::response::IntoResponse {
    match wiki_service::create_page(&state, body).await {
        Ok(page) => JsonResponse(StatusCode::CREATED, ApiResponse::success("Page created", page)),
        Err(e) => JsonResponse(StatusCode::BAD_REQUEST, ApiResponse::error(e)),
    }
}

// ─── Update ───────────────────────────────────────────────────────────────────

pub async fn update_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<UpdateWikiPageRequest>,
) -> impl axum::response::IntoResponse {
    match wiki_service::update_page(&state, &id, body).await {
        Ok(page) => JsonResponse(StatusCode::OK, ApiResponse::success("Page updated", page)),
        Err(e) => JsonResponse(StatusCode::BAD_REQUEST, ApiResponse::error(e)),
    }
}

// ─── Delete ───────────────────────────────────────────────────────────────────

pub async fn delete_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match wiki_service::delete_page(&state, &id).await {
        Ok(()) => JsonResponse(
            StatusCode::OK,
            ApiResponse::<()>::success_no_data("Page deleted"),
        ),
        Err(e) => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error(e)),
    }
}

// ─── Publish / Unpublish ──────────────────────────────────────────────────────

pub async fn publish_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match wiki_service::publish_page(&state, &id).await {
        Ok(page) => JsonResponse(StatusCode::OK, ApiResponse::success("Page published", page)),
        Err(e) => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error(e)),
    }
}

pub async fn unpublish_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    match wiki_service::unpublish_page(&state, &id).await {
        Ok(page) => JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Page moved back to draft", page),
        ),
        Err(e) => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error(e)),
    }
}

// ─── Reorder ──────────────────────────────────────────────────────────────────

pub async fn reorder_page(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<ReorderWikiPageRequest>,
) -> impl axum::response::IntoResponse {
    match wiki_service::reorder_page(&state, &id, body).await {
        Ok(page) => JsonResponse(StatusCode::OK, ApiResponse::success("Page reordered", page)),
        Err(e) => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error(e)),
    }
}

// ─── Versions ─────────────────────────────────────────────────────────────────

pub async fn get_versions(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl axum::response::IntoResponse {
    let versions = wiki_service::get_versions(&state, &id).await;
    JsonResponse(
        StatusCode::OK,
        ApiResponse::success("Fetched version history", versions),
    )
}

pub async fn get_version(
    State(state): State<Arc<AppState>>,
    Path((id, version)): Path<(String, i32)>,
) -> impl axum::response::IntoResponse {
    match wiki_service::get_version(&state, &id, version).await {
        Some(v) => JsonResponse(StatusCode::OK, ApiResponse::success("Version found", v)),
        None => JsonResponse(
            StatusCode::NOT_FOUND,
            ApiResponse::error("Version not found"),
        ),
    }
}

// ─── Search ───────────────────────────────────────────────────────────────────

pub async fn search_pages(
    State(state): State<Arc<AppState>>,
    Query(query): Query<WikiSearchQuery>,
) -> Response {
    let q = query.q.unwrap_or_default();
    if q.trim().is_empty() {
        return JsonResponse(
            StatusCode::BAD_REQUEST,
            ApiResponse::<()>::error("Query parameter 'q' is required"),
        )
        .into_response();
    }
    let results = wiki_service::search_pages(&state, &q).await;
    JsonResponse(
        StatusCode::OK,
        ApiResponse::success(format!("Found {} result(s)", results.len()), results),
    )
    .into_response()
}
