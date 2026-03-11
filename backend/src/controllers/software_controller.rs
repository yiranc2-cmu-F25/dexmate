use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    models::software::{
        CreatePackageRequest, CreateReviewRequest, CreateVersionRequest, DownloadRequest,
        PackageQuery, UpdatePackageRequest, UpdateReviewRequest,
    },
    services::software_service::SoftwareService,
    utils::response::{ApiResponse, JsonResponse},
};

// ── Packages ──────────────────────────────────────────────────────────────────

pub async fn list_packages(
    State(state): State<Arc<AppState>>,
    Query(query): Query<PackageQuery>,
) -> JsonResponse<serde_json::Value> {
    let packages = SoftwareService::list_packages(&state, query).await;
    JsonResponse(
        StatusCode::OK,
        ApiResponse::success("Packages fetched", serde_json::json!({ "packages": packages })),
    )
}

pub async fn get_package(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> JsonResponse<serde_json::Value> {
    match SoftwareService::get_package_by_slug(&state, &slug).await {
        Some(pkg) => JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Package fetched", serde_json::json!({ "package": pkg })),
        ),
        None => JsonResponse(
            StatusCode::NOT_FOUND,
            ApiResponse::error("Package not found"),
        ),
    }
}

pub async fn create_package(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreatePackageRequest>,
) -> JsonResponse<serde_json::Value> {
    match SoftwareService::create_package(&state, req).await {
        Ok(pkg) => JsonResponse(
            StatusCode::CREATED,
            ApiResponse::success("Package created", serde_json::json!({ "package": pkg })),
        ),
        Err(msg) => JsonResponse(StatusCode::CONFLICT, ApiResponse::error(msg)),
    }
}

pub async fn update_package(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdatePackageRequest>,
) -> JsonResponse<serde_json::Value> {
    match SoftwareService::update_package(&state, &id, req).await {
        Some(pkg) => JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Package updated", serde_json::json!({ "package": pkg })),
        ),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
    }
}

pub async fn delete_package(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> JsonResponse<serde_json::Value> {
    if SoftwareService::delete_package(&state, &id).await {
        JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Package deleted", serde_json::json!({})),
        )
    } else {
        JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found"))
    }
}

pub async fn set_featured(
    State(state): State<Arc<AppState>>,
    Path((id, featured)): Path<(String, bool)>,
) -> JsonResponse<serde_json::Value> {
    match SoftwareService::set_featured(&state, &id, featured).await {
        Some(pkg) => JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Featured status updated", serde_json::json!({ "package": pkg })),
        ),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
    }
}

// ── Versions ──────────────────────────────────────────────────────────────────

pub async fn list_versions(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => {
            let versions = SoftwareService::list_versions(&state, &p.id).await;
            JsonResponse(
                StatusCode::OK,
                ApiResponse::success("Versions fetched", serde_json::json!({ "versions": versions })),
            )
        }
    }
}

pub async fn get_version(
    State(state): State<Arc<AppState>>,
    Path((slug, version)): Path<(String, String)>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => match SoftwareService::get_version(&state, &p.id, &version).await {
            Some(v) => JsonResponse(
                StatusCode::OK,
                ApiResponse::success("Version fetched", serde_json::json!({ "version": v })),
            ),
            None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Version not found")),
        },
    }
}

pub async fn create_version(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    Json(req): Json<CreateVersionRequest>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => match SoftwareService::create_version(&state, &p.id, req).await {
            Ok(v) => JsonResponse(
                StatusCode::CREATED,
                ApiResponse::success("Version created", serde_json::json!({ "version": v })),
            ),
            Err(msg) => JsonResponse(StatusCode::CONFLICT, ApiResponse::error(msg)),
        },
    }
}

pub async fn record_download(
    State(state): State<Arc<AppState>>,
    Path((slug, version)): Path<(String, String)>,
    Json(req): Json<DownloadRequest>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => match SoftwareService::record_download(&state, &p.id, &version, req).await {
            Some(v) => JsonResponse(
                StatusCode::OK,
                ApiResponse::success("Download recorded", serde_json::json!({ "version": v })),
            ),
            None => JsonResponse(
                StatusCode::NOT_FOUND,
                ApiResponse::error("Version or platform not found"),
            ),
        },
    }
}

// ── Reviews ───────────────────────────────────────────────────────────────────

pub async fn list_reviews(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => {
            let reviews = SoftwareService::list_reviews(&state, &p.id).await;
            JsonResponse(
                StatusCode::OK,
                ApiResponse::success("Reviews fetched", serde_json::json!({ "reviews": reviews })),
            )
        }
    }
}

pub async fn create_review(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    Json(req): Json<CreateReviewRequest>,
) -> JsonResponse<serde_json::Value> {
    let pkg = SoftwareService::get_package_by_slug(&state, &slug).await;
    match pkg {
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Package not found")),
        Some(p) => match SoftwareService::create_review(&state, &p.id, req).await {
            Ok(r) => JsonResponse(
                StatusCode::CREATED,
                ApiResponse::success("Review created", serde_json::json!({ "review": r })),
            ),
            Err(msg) => JsonResponse(StatusCode::BAD_REQUEST, ApiResponse::error(msg)),
        },
    }
}

pub async fn update_review(
    State(state): State<Arc<AppState>>,
    Path((_slug, review_id)): Path<(String, String)>,
    Json(req): Json<UpdateReviewRequest>,
) -> JsonResponse<serde_json::Value> {
    match SoftwareService::update_review(&state, &review_id, req).await {
        Some(r) => JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Review updated", serde_json::json!({ "review": r })),
        ),
        None => JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Review not found")),
    }
}

pub async fn delete_review(
    State(state): State<Arc<AppState>>,
    Path((_slug, review_id)): Path<(String, String)>,
) -> JsonResponse<serde_json::Value> {
    if SoftwareService::delete_review(&state, &review_id).await {
        JsonResponse(
            StatusCode::OK,
            ApiResponse::success("Review deleted", serde_json::json!({})),
        )
    } else {
        JsonResponse(StatusCode::NOT_FOUND, ApiResponse::error("Review not found"))
    }
}

// ── Categories ────────────────────────────────────────────────────────────────

pub async fn list_categories(
    State(state): State<Arc<AppState>>,
) -> JsonResponse<serde_json::Value> {
    let cats = SoftwareService::list_categories(&state).await;
    JsonResponse(
        StatusCode::OK,
        ApiResponse::success("Categories fetched", serde_json::json!({ "categories": cats })),
    )
}
