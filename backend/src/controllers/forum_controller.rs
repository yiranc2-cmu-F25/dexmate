use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    response::IntoResponse,
    Json,
};
use std::sync::Arc;

use crate::{
    app_state::AppState,
    models::forum::{
        AddBookmarkRequest, AddReactionRequest, CreateCategoryRequest, CreateReportRequest,
        CreateReplyRequest, CreateTagRequest, CreateTopicRequest, ModerationLogQuery,
        ModerationReportQuery, ReactionTarget, RemoveReactionRequest, ResolveReportRequest,
        TopicListQuery, UpdateCategoryRequest, UpdateReplyRequest, UpdateTopicRequest,
    },
    services::forum_service::ForumService,
    utils::{errors::AppError, response::ApiResponse},
};

// ─── Helper: extract caller identity from headers (no JWT required) ──────────

fn caller_id(headers: &HeaderMap) -> String {
    headers
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("mock-admin-id")
        .to_string()
}

fn caller_name(headers: &HeaderMap) -> String {
    headers
        .get("x-user-name")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("Admin User")
        .to_string()
}

fn caller_role(headers: &HeaderMap) -> String {
    headers
        .get("x-user-role")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("admin")
        .to_string()
}

fn is_mod(headers: &HeaderMap) -> bool {
    let role = caller_role(headers);
    role == "admin" || role == "moderator"
}

fn is_admin(headers: &HeaderMap) -> bool {
    caller_role(headers) == "admin"
}

// ─── Categories ───────────────────────────────────────────────────────────────

/// GET /forum/categories
pub async fn list_categories(
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let categories = ForumService::list_categories(&state).await;
    Ok(Json(ApiResponse::success("Categories fetched", categories)))
}

/// GET /forum/categories/:id
pub async fn get_category(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let cat = ForumService::get_category(&state, &id).await?;
    Ok(Json(ApiResponse::success("Category fetched", cat)))
}

/// POST /forum/categories
pub async fn create_category(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateCategoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    let cat = ForumService::create_category(&state, req).await?;
    Ok(Json(ApiResponse::success("Category created", cat)))
}

/// PUT /forum/categories/:id
pub async fn update_category(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(req): Json<UpdateCategoryRequest>,
) -> Result<impl IntoResponse, AppError> {
    let cat = ForumService::update_category(&state, &id, req).await?;
    Ok(Json(ApiResponse::success("Category updated", cat)))
}

/// DELETE /forum/categories/:id
pub async fn delete_category(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    ForumService::delete_category(&state, &id).await?;
    Ok(Json(ApiResponse::success_no_data("Category deleted")))
}

// ─── Tags ─────────────────────────────────────────────────────────────────────

/// GET /forum/tags
pub async fn list_tags(
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, AppError> {
    let tags = ForumService::list_tags(&state).await;
    Ok(Json(ApiResponse::success("Tags fetched", tags)))
}

/// POST /forum/tags
pub async fn create_tag(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateTagRequest>,
) -> Result<impl IntoResponse, AppError> {
    let tag = ForumService::create_tag(&state, req).await?;
    Ok(Json(ApiResponse::success("Tag created", tag)))
}

/// DELETE /forum/tags/:id
pub async fn delete_tag(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    ForumService::delete_tag(&state, &id).await?;
    Ok(Json(ApiResponse::success_no_data("Tag deleted")))
}

// ─── Topics ───────────────────────────────────────────────────────────────────

/// GET /forum/topics
pub async fn list_topics(
    State(state): State<Arc<AppState>>,
    Query(query): Query<TopicListQuery>,
) -> Result<impl IntoResponse, AppError> {
    let result = ForumService::list_topics(&state, query).await;
    Ok(Json(ApiResponse::success("Topics fetched", result)))
}

/// GET /forum/topics/:id
pub async fn get_topic(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    ForumService::increment_view(&state, &id).await.ok();
    let topic = ForumService::get_topic(&state, &id).await?;
    Ok(Json(ApiResponse::success("Topic fetched", topic)))
}

/// POST /forum/topics
pub async fn create_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateTopicRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let user_name = caller_name(&headers);
    let topic = ForumService::create_topic(&state, req, &user_id, &user_name).await?;
    Ok(Json(ApiResponse::success("Topic created", topic)))
}

/// PUT /forum/topics/:id
pub async fn update_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateTopicRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let topic =
        ForumService::update_topic(&state, &id, req, &user_id, is_mod(&headers)).await?;
    Ok(Json(ApiResponse::success("Topic updated", topic)))
}

/// DELETE /forum/topics/:id
pub async fn delete_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    ForumService::delete_topic(&state, &id, &user_id, is_admin(&headers)).await?;
    Ok(Json(ApiResponse::success_no_data("Topic deleted")))
}

/// PATCH /forum/topics/:id/pin
pub async fn pin_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_pinned(
        &state,
        &id,
        true,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic pinned", topic)))
}

/// PATCH /forum/topics/:id/unpin
pub async fn unpin_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_pinned(
        &state,
        &id,
        false,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic unpinned", topic)))
}

/// PATCH /forum/topics/:id/lock
pub async fn lock_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_locked(
        &state,
        &id,
        true,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic locked", topic)))
}

/// PATCH /forum/topics/:id/unlock
pub async fn unlock_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_locked(
        &state,
        &id,
        false,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic unlocked", topic)))
}

/// PATCH /forum/topics/:id/hide
pub async fn hide_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_hidden(
        &state,
        &id,
        true,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic hidden", topic)))
}

/// PATCH /forum/topics/:id/unhide
pub async fn unhide_topic(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let topic = ForumService::set_topic_hidden(
        &state,
        &id,
        false,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Topic unhidden", topic)))
}

// ─── Replies ──────────────────────────────────────────────────────────────────

/// GET /forum/topics/:id/replies
pub async fn list_replies(
    State(state): State<Arc<AppState>>,
    Path(topic_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let replies = ForumService::list_replies(&state, &topic_id).await;
    Ok(Json(ApiResponse::success("Replies fetched", replies)))
}

/// POST /forum/topics/:id/replies
pub async fn create_reply(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(topic_id): Path<String>,
    Json(req): Json<CreateReplyRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let user_name = caller_name(&headers);
    let reply =
        ForumService::create_reply(&state, &topic_id, req, &user_id, &user_name).await?;
    Ok(Json(ApiResponse::success("Reply created", reply)))
}

/// PUT /forum/replies/:id
pub async fn update_reply(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateReplyRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let reply =
        ForumService::update_reply(&state, &id, req, &user_id, is_mod(&headers)).await?;
    Ok(Json(ApiResponse::success("Reply updated", reply)))
}

/// DELETE /forum/replies/:id
pub async fn delete_reply(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    ForumService::delete_reply(&state, &id, &user_id, is_admin(&headers)).await?;
    Ok(Json(ApiResponse::success_no_data("Reply deleted")))
}

/// PATCH /forum/replies/:id/solution
pub async fn mark_solution(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let reply =
        ForumService::mark_solution(&state, &id, true, &user_id, is_mod(&headers)).await?;
    Ok(Json(ApiResponse::success("Reply marked as solution", reply)))
}

/// PATCH /forum/replies/:id/unsolution
pub async fn unmark_solution(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let reply =
        ForumService::mark_solution(&state, &id, false, &user_id, is_mod(&headers)).await?;
    Ok(Json(ApiResponse::success("Solution mark removed", reply)))
}

/// PATCH /forum/replies/:id/hide
pub async fn hide_reply(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let reply = ForumService::set_reply_hidden(
        &state,
        &id,
        true,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Reply hidden", reply)))
}

/// PATCH /forum/replies/:id/unhide
pub async fn unhide_reply(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let reply = ForumService::set_reply_hidden(
        &state,
        &id,
        false,
        &caller_id(&headers),
        &caller_name(&headers),
    )
    .await?;
    Ok(Json(ApiResponse::success("Reply unhidden", reply)))
}

// ─── Reactions ────────────────────────────────────────────────────────────────

/// GET /forum/topics/:id/reactions
pub async fn get_topic_reactions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let uid = caller_id(&headers);
    let result =
        ForumService::get_reactions(&state, ReactionTarget::Topic, &id, Some(&uid)).await;
    Ok(Json(ApiResponse::success("Reactions fetched", result)))
}

/// GET /forum/replies/:id/reactions
pub async fn get_reply_reactions(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let uid = caller_id(&headers);
    let result =
        ForumService::get_reactions(&state, ReactionTarget::Reply, &id, Some(&uid)).await;
    Ok(Json(ApiResponse::success("Reactions fetched", result)))
}

/// POST /forum/reactions
pub async fn add_reaction(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AddReactionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let result = ForumService::add_reaction(&state, req, &user_id).await?;
    Ok(Json(ApiResponse::success("Reaction added", result)))
}

/// DELETE /forum/reactions
pub async fn remove_reaction(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<RemoveReactionRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let result = ForumService::remove_reaction(
        &state,
        req.target_type,
        &req.target_id,
        &req.emoji,
        &user_id,
    )
    .await?;
    Ok(Json(ApiResponse::success("Reaction removed", result)))
}

// ─── Bookmarks ────────────────────────────────────────────────────────────────

/// GET /forum/bookmarks
pub async fn list_bookmarks(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let bookmarks = ForumService::list_bookmarks(&state, &user_id).await;
    Ok(Json(ApiResponse::success("Bookmarks fetched", bookmarks)))
}

/// POST /forum/bookmarks
pub async fn add_bookmark(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<AddBookmarkRequest>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    let bookmark = ForumService::add_bookmark(&state, &req.topic_id, &user_id).await?;
    Ok(Json(ApiResponse::success("Bookmark added", bookmark)))
}

/// DELETE /forum/bookmarks/:topic_id
pub async fn remove_bookmark(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(topic_id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let user_id = caller_id(&headers);
    ForumService::remove_bookmark(&state, &topic_id, &user_id).await?;
    Ok(Json(ApiResponse::success_no_data("Bookmark removed")))
}

// ─── Reports ──────────────────────────────────────────────────────────────────

/// POST /forum/reports
pub async fn create_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<CreateReportRequest>,
) -> Result<impl IntoResponse, AppError> {
    let reporter_id = caller_id(&headers);
    let report = ForumService::create_report(&state, req, &reporter_id).await?;
    Ok(Json(ApiResponse::success("Report submitted", report)))
}

/// GET /forum/moderation/reports
pub async fn list_reports(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ModerationReportQuery>,
) -> Result<impl IntoResponse, AppError> {
    let (reports, total) = ForumService::list_reports(&state, query).await;
    Ok(Json(ApiResponse::success(
        "Reports fetched",
        serde_json::json!({ "reports": reports, "total": total }),
    )))
}

/// PATCH /forum/moderation/reports/:id/resolve
pub async fn resolve_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<ResolveReportRequest>,
) -> Result<impl IntoResponse, AppError> {
    let mod_id = caller_id(&headers);
    let mod_name = caller_name(&headers);
    let report =
        ForumService::resolve_report(&state, &id, req.note, &mod_id, &mod_name).await?;
    Ok(Json(ApiResponse::success("Report resolved", report)))
}

/// PATCH /forum/moderation/reports/:id/dismiss
pub async fn dismiss_report(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<ResolveReportRequest>,
) -> Result<impl IntoResponse, AppError> {
    let mod_id = caller_id(&headers);
    let mod_name = caller_name(&headers);
    let report =
        ForumService::dismiss_report(&state, &id, req.note, &mod_id, &mod_name).await?;
    Ok(Json(ApiResponse::success("Report dismissed", report)))
}

/// GET /forum/moderation/logs
pub async fn list_mod_logs(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ModerationLogQuery>,
) -> Result<impl IntoResponse, AppError> {
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).min(100);
    let (logs, total) = ForumService::list_mod_logs(
        &state,
        query.action.as_deref(),
        query.target_type.as_deref(),
        page,
        per_page,
    )
    .await;
    Ok(Json(ApiResponse::success(
        "Moderation logs fetched",
        serde_json::json!({
            "logs": logs,
            "total": total,
            "page": page,
            "per_page": per_page
        }),
    )))
}
