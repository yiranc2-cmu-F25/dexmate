use chrono::Utc;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    app_state::AppState,
    models::forum::{
        AddReactionRequest, Bookmark, Category, CreateCategoryRequest, CreateReportRequest,
        CreateReplyRequest, CreateTagRequest, CreateTopicRequest, ModerationLog,
        ModerationReportQuery, Reaction, ReactionSummary, ReactionsResponse, ReactionTarget,
        Reply, Report, ReportStatus, Tag, Topic, TopicListQuery, TopicListResponse, TopicResponse,
        UpdateCategoryRequest, UpdateReplyRequest, UpdateTopicRequest,
    },
    utils::errors::AppError,
};

pub struct ForumService;

impl ForumService {
    // ─── Categories ──────────────────────────────────────────────────────────

    pub async fn list_categories(state: &Arc<AppState>) -> Vec<Category> {
        state.forum_categories.read().await.clone()
    }

    pub async fn get_category(state: &Arc<AppState>, id: &str) -> Result<Category, AppError> {
        state
            .forum_categories
            .read()
            .await
            .iter()
            .find(|c| c.id == id || c.slug == id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("Category '{}' not found", id)))
    }

    pub async fn create_category(
        state: &Arc<AppState>,
        req: CreateCategoryRequest,
    ) -> Result<Category, AppError> {
        let mut cats = state.forum_categories.write().await;
        if cats.iter().any(|c| c.slug == req.slug) {
            return Err(AppError::BadRequest(format!(
                "Category slug '{}' already exists",
                req.slug
            )));
        }
        let now = Utc::now();
        let cat = Category {
            id: Uuid::new_v4().to_string(),
            name: req.name,
            slug: req.slug,
            description: req.description.unwrap_or_default(),
            color: req.color.unwrap_or_else(|| "#6366f1".to_string()),
            icon: req.icon.unwrap_or_else(|| "💬".to_string()),
            display_order: req.display_order.unwrap_or_else(|| cats.len() as i32),
            created_at: now,
            updated_at: now,
        };
        cats.push(cat.clone());
        Ok(cat)
    }

    pub async fn update_category(
        state: &Arc<AppState>,
        id: &str,
        req: UpdateCategoryRequest,
    ) -> Result<Category, AppError> {
        let mut cats = state.forum_categories.write().await;
        let cat = cats
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Category '{}' not found", id)))?;
        if let Some(v) = req.name { cat.name = v; }
        if let Some(v) = req.slug { cat.slug = v; }
        if let Some(v) = req.description { cat.description = v; }
        if let Some(v) = req.color { cat.color = v; }
        if let Some(v) = req.icon { cat.icon = v; }
        if let Some(v) = req.display_order { cat.display_order = v; }
        cat.updated_at = Utc::now();
        Ok(cat.clone())
    }

    pub async fn delete_category(state: &Arc<AppState>, id: &str) -> Result<(), AppError> {
        let mut cats = state.forum_categories.write().await;
        let pos = cats
            .iter()
            .position(|c| c.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Category '{}' not found", id)))?;
        cats.remove(pos);
        Ok(())
    }

    // ─── Tags ────────────────────────────────────────────────────────────────

    pub async fn list_tags(state: &Arc<AppState>) -> Vec<Tag> {
        state.forum_tags.read().await.clone()
    }

    pub async fn create_tag(
        state: &Arc<AppState>,
        req: CreateTagRequest,
    ) -> Result<Tag, AppError> {
        let mut tags = state.forum_tags.write().await;
        if tags.iter().any(|t| t.slug == req.slug) {
            return Err(AppError::BadRequest(format!(
                "Tag slug '{}' already exists",
                req.slug
            )));
        }
        let tag = Tag {
            id: Uuid::new_v4().to_string(),
            name: req.name,
            slug: req.slug,
            created_at: Utc::now(),
        };
        tags.push(tag.clone());
        Ok(tag)
    }

    pub async fn delete_tag(state: &Arc<AppState>, id: &str) -> Result<(), AppError> {
        let mut tags = state.forum_tags.write().await;
        let pos = tags
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Tag '{}' not found", id)))?;
        tags.remove(pos);
        Ok(())
    }

    // ─── Topics ──────────────────────────────────────────────────────────────

    async fn build_topic_response(
        state: &Arc<AppState>,
        topic: &Topic,
    ) -> TopicResponse {
        let reply_count = state
            .forum_replies
            .read()
            .await
            .iter()
            .filter(|r| r.topic_id == topic.id && !r.is_hidden)
            .count() as u64;

        let category_name = state
            .forum_categories
            .read()
            .await
            .iter()
            .find(|c| c.id == topic.category_id)
            .map(|c| c.name.clone())
            .unwrap_or_default();

        TopicResponse {
            id: topic.id.clone(),
            category_id: topic.category_id.clone(),
            category_name,
            author_id: topic.author_id.clone(),
            author_name: topic.author_name.clone(),
            title: topic.title.clone(),
            content: topic.content.clone(),
            tags: topic.tags.clone(),
            is_pinned: topic.is_pinned,
            is_locked: topic.is_locked,
            is_hidden: topic.is_hidden,
            view_count: topic.view_count,
            reply_count,
            created_at: topic.created_at,
            updated_at: topic.updated_at,
        }
    }

    pub async fn list_topics(
        state: &Arc<AppState>,
        query: TopicListQuery,
    ) -> TopicListResponse {
        let page = query.page.unwrap_or(1).max(1);
        let per_page = query.per_page.unwrap_or(20).min(100);
        let include_hidden = query.include_hidden.unwrap_or(false);

        let topics = state.forum_topics.read().await;
        let mut filtered: Vec<&Topic> = topics
            .iter()
            .filter(|t| include_hidden || !t.is_hidden)
            .filter(|t| {
                query
                    .category_id
                    .as_ref()
                    .map(|cid| &t.category_id == cid)
                    .unwrap_or(true)
            })
            .filter(|t| {
                query
                    .tag
                    .as_ref()
                    .map(|tag| t.tags.contains(tag))
                    .unwrap_or(true)
            })
            .filter(|t| {
                query
                    .search
                    .as_ref()
                    .map(|s| {
                        let lower = s.to_lowercase();
                        t.title.to_lowercase().contains(&lower)
                            || t.content.to_lowercase().contains(&lower)
                    })
                    .unwrap_or(true)
            })
            .collect();

        // Pinned first, then by created_at desc
        filtered.sort_by(|a, b| {
            b.is_pinned
                .cmp(&a.is_pinned)
                .then(b.created_at.cmp(&a.created_at))
        });

        let total = filtered.len() as u64;
        let total_pages = (total + per_page - 1) / per_page;
        let start = ((page - 1) * per_page) as usize;
        let page_items: Vec<Topic> = filtered
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .cloned()
            .collect();
        drop(topics);

        let mut responses = Vec::new();
        for t in &page_items {
            responses.push(Self::build_topic_response(state, t).await);
        }

        TopicListResponse {
            topics: responses,
            total,
            page,
            per_page,
            total_pages,
        }
    }

    pub async fn get_topic(state: &Arc<AppState>, id: &str) -> Result<TopicResponse, AppError> {
        let topic = {
            let topics = state.forum_topics.read().await;
            topics
                .iter()
                .find(|t| t.id == id)
                .cloned()
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?
        };
        Ok(Self::build_topic_response(state, &topic).await)
    }

    pub async fn increment_view(state: &Arc<AppState>, id: &str) -> Result<(), AppError> {
        let mut topics = state.forum_topics.write().await;
        let topic = topics
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
        topic.view_count += 1;
        Ok(())
    }

    pub async fn create_topic(
        state: &Arc<AppState>,
        req: CreateTopicRequest,
        author_id: &str,
        author_name: &str,
    ) -> Result<TopicResponse, AppError> {
        // validate category exists
        {
            let cats = state.forum_categories.read().await;
            if !cats.iter().any(|c| c.id == req.category_id) {
                return Err(AppError::NotFound(format!(
                    "Category '{}' not found",
                    req.category_id
                )));
            }
        }
        let now = Utc::now();
        let topic = Topic {
            id: Uuid::new_v4().to_string(),
            category_id: req.category_id,
            author_id: author_id.to_string(),
            author_name: author_name.to_string(),
            title: req.title,
            content: req.content,
            tags: req.tags.unwrap_or_default(),
            is_pinned: false,
            is_locked: false,
            is_hidden: false,
            view_count: 0,
            created_at: now,
            updated_at: now,
        };
        state.forum_topics.write().await.push(topic.clone());
        Ok(Self::build_topic_response(state, &topic).await)
    }

    pub async fn update_topic(
        state: &Arc<AppState>,
        id: &str,
        req: UpdateTopicRequest,
        user_id: &str,
        is_mod: bool,
    ) -> Result<TopicResponse, AppError> {
        let topic = {
            let mut topics = state.forum_topics.write().await;
            let topic = topics
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
            if !is_mod && topic.author_id != user_id {
                return Err(AppError::Forbidden(
                    "You can only edit your own topics".to_string(),
                ));
            }
            if let Some(v) = req.title { topic.title = v; }
            if let Some(v) = req.content { topic.content = v; }
            if let Some(v) = req.tags { topic.tags = v; }
            if let Some(v) = req.category_id { topic.category_id = v; }
            topic.updated_at = Utc::now();
            topic.clone()
        };
        Ok(Self::build_topic_response(state, &topic).await)
    }

    pub async fn delete_topic(
        state: &Arc<AppState>,
        id: &str,
        user_id: &str,
        is_admin: bool,
    ) -> Result<(), AppError> {
        let mut topics = state.forum_topics.write().await;
        let pos = topics
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
        if !is_admin && topics[pos].author_id != user_id {
            return Err(AppError::Forbidden(
                "You can only delete your own topics".to_string(),
            ));
        }
        topics.remove(pos);
        Ok(())
    }

    pub async fn set_topic_pinned(
        state: &Arc<AppState>,
        id: &str,
        pinned: bool,
        actor_id: &str,
        actor_name: &str,
    ) -> Result<TopicResponse, AppError> {
        let topic = {
            let mut topics = state.forum_topics.write().await;
            let topic = topics
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
            topic.is_pinned = pinned;
            topic.updated_at = Utc::now();
            topic.clone()
        };
        Self::write_mod_log(
            state,
            if pinned { "pin_topic" } else { "unpin_topic" },
            "topic",
            id,
            actor_id,
            actor_name,
            None,
        )
        .await;
        Ok(Self::build_topic_response(state, &topic).await)
    }

    pub async fn set_topic_locked(
        state: &Arc<AppState>,
        id: &str,
        locked: bool,
        actor_id: &str,
        actor_name: &str,
    ) -> Result<TopicResponse, AppError> {
        let topic = {
            let mut topics = state.forum_topics.write().await;
            let topic = topics
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
            topic.is_locked = locked;
            topic.updated_at = Utc::now();
            topic.clone()
        };
        Self::write_mod_log(
            state,
            if locked { "lock_topic" } else { "unlock_topic" },
            "topic",
            id,
            actor_id,
            actor_name,
            None,
        )
        .await;
        Ok(Self::build_topic_response(state, &topic).await)
    }

    pub async fn set_topic_hidden(
        state: &Arc<AppState>,
        id: &str,
        hidden: bool,
        actor_id: &str,
        actor_name: &str,
    ) -> Result<TopicResponse, AppError> {
        let topic = {
            let mut topics = state.forum_topics.write().await;
            let topic = topics
                .iter_mut()
                .find(|t| t.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", id)))?;
            topic.is_hidden = hidden;
            topic.updated_at = Utc::now();
            topic.clone()
        };
        Self::write_mod_log(
            state,
            if hidden { "hide_topic" } else { "unhide_topic" },
            "topic",
            id,
            actor_id,
            actor_name,
            None,
        )
        .await;
        Ok(Self::build_topic_response(state, &topic).await)
    }

    // ─── Replies ─────────────────────────────────────────────────────────────

    pub async fn list_replies(state: &Arc<AppState>, topic_id: &str) -> Vec<Reply> {
        state
            .forum_replies
            .read()
            .await
            .iter()
            .filter(|r| r.topic_id == topic_id)
            .cloned()
            .collect()
    }

    pub async fn create_reply(
        state: &Arc<AppState>,
        topic_id: &str,
        req: CreateReplyRequest,
        author_id: &str,
        author_name: &str,
    ) -> Result<Reply, AppError> {
        // topic must exist and not be locked
        {
            let topics = state.forum_topics.read().await;
            let topic = topics
                .iter()
                .find(|t| t.id == topic_id)
                .ok_or_else(|| AppError::NotFound(format!("Topic '{}' not found", topic_id)))?;
            if topic.is_locked {
                return Err(AppError::BadRequest(
                    "This topic is locked and does not accept new replies".to_string(),
                ));
            }
        }
        let now = Utc::now();
        let reply = Reply {
            id: Uuid::new_v4().to_string(),
            topic_id: topic_id.to_string(),
            parent_reply_id: req.parent_reply_id,
            author_id: author_id.to_string(),
            author_name: author_name.to_string(),
            content: req.content,
            is_solution: false,
            is_hidden: false,
            created_at: now,
            updated_at: now,
        };
        state.forum_replies.write().await.push(reply.clone());
        Ok(reply)
    }

    pub async fn update_reply(
        state: &Arc<AppState>,
        id: &str,
        req: UpdateReplyRequest,
        user_id: &str,
        is_mod: bool,
    ) -> Result<Reply, AppError> {
        let mut replies = state.forum_replies.write().await;
        let reply = replies
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Reply '{}' not found", id)))?;
        if !is_mod && reply.author_id != user_id {
            return Err(AppError::Forbidden(
                "You can only edit your own replies".to_string(),
            ));
        }
        reply.content = req.content;
        reply.updated_at = Utc::now();
        Ok(reply.clone())
    }

    pub async fn delete_reply(
        state: &Arc<AppState>,
        id: &str,
        user_id: &str,
        is_admin: bool,
    ) -> Result<(), AppError> {
        let mut replies = state.forum_replies.write().await;
        let pos = replies
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| AppError::NotFound(format!("Reply '{}' not found", id)))?;
        if !is_admin && replies[pos].author_id != user_id {
            return Err(AppError::Forbidden(
                "You can only delete your own replies".to_string(),
            ));
        }
        replies.remove(pos);
        Ok(())
    }

    pub async fn mark_solution(
        state: &Arc<AppState>,
        reply_id: &str,
        is_solution: bool,
        user_id: &str,
        is_mod: bool,
    ) -> Result<Reply, AppError> {
        // find reply, check topic author
        let topic_id = {
            let replies = state.forum_replies.read().await;
            replies
                .iter()
                .find(|r| r.id == reply_id)
                .map(|r| r.topic_id.clone())
                .ok_or_else(|| AppError::NotFound(format!("Reply '{}' not found", reply_id)))?
        };

        if !is_mod {
            let topics = state.forum_topics.read().await;
            let topic = topics
                .iter()
                .find(|t| t.id == topic_id)
                .ok_or_else(|| AppError::NotFound("Topic not found".to_string()))?;
            if topic.author_id != user_id {
                return Err(AppError::Forbidden(
                    "Only the topic author or moderators can mark a solution".to_string(),
                ));
            }
        }

        // Clear existing solution in topic, then mark this one
        {
            let mut replies = state.forum_replies.write().await;
            for r in replies.iter_mut().filter(|r| r.topic_id == topic_id) {
                r.is_solution = false;
            }
            let reply = replies
                .iter_mut()
                .find(|r| r.id == reply_id)
                .ok_or_else(|| AppError::NotFound(format!("Reply '{}' not found", reply_id)))?;
            reply.is_solution = is_solution;
            reply.updated_at = Utc::now();
            Ok(reply.clone())
        }
    }

    pub async fn set_reply_hidden(
        state: &Arc<AppState>,
        id: &str,
        hidden: bool,
        actor_id: &str,
        actor_name: &str,
    ) -> Result<Reply, AppError> {
        let reply = {
            let mut replies = state.forum_replies.write().await;
            let reply = replies
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Reply '{}' not found", id)))?;
            reply.is_hidden = hidden;
            reply.updated_at = Utc::now();
            reply.clone()
        };
        Self::write_mod_log(
            state,
            if hidden { "hide_reply" } else { "unhide_reply" },
            "reply",
            id,
            actor_id,
            actor_name,
            None,
        )
        .await;
        Ok(reply)
    }

    // ─── Reactions ───────────────────────────────────────────────────────────

    pub async fn get_reactions(
        state: &Arc<AppState>,
        target_type: ReactionTarget,
        target_id: &str,
        viewer_user_id: Option<&str>,
    ) -> ReactionsResponse {
        let reactions = state.forum_reactions.read().await;
        let target_reactions: Vec<&Reaction> = reactions
            .iter()
            .filter(|r| r.target_id == target_id && r.target_type == target_type)
            .collect();

        // aggregate by emoji
        let mut map: std::collections::HashMap<String, (u64, bool)> =
            std::collections::HashMap::new();
        for r in &target_reactions {
            let entry = map.entry(r.emoji.clone()).or_insert((0, false));
            entry.0 += 1;
            if viewer_user_id.map(|uid| uid == r.user_id).unwrap_or(false) {
                entry.1 = true;
            }
        }

        let mut summaries: Vec<ReactionSummary> = map
            .into_iter()
            .map(|(emoji, (count, reacted_by_me))| ReactionSummary {
                emoji,
                count,
                reacted_by_me,
            })
            .collect();
        summaries.sort_by(|a, b| b.count.cmp(&a.count));

        ReactionsResponse {
            target_id: target_id.to_string(),
            reactions: summaries,
        }
    }

    pub async fn add_reaction(
        state: &Arc<AppState>,
        req: AddReactionRequest,
        user_id: &str,
    ) -> Result<ReactionsResponse, AppError> {
        {
            let reactions = state.forum_reactions.read().await;
            let duplicate = reactions.iter().any(|r| {
                r.target_id == req.target_id
                    && r.target_type == req.target_type
                    && r.user_id == user_id
                    && r.emoji == req.emoji
            });
            if duplicate {
                return Err(AppError::BadRequest(
                    "You have already added this reaction".to_string(),
                ));
            }
        }
        let reaction = Reaction {
            id: Uuid::new_v4().to_string(),
            target_type: req.target_type.clone(),
            target_id: req.target_id.clone(),
            user_id: user_id.to_string(),
            emoji: req.emoji,
            created_at: Utc::now(),
        };
        state.forum_reactions.write().await.push(reaction);
        Ok(
            Self::get_reactions(state, req.target_type, &req.target_id, Some(user_id))
                .await,
        )
    }

    pub async fn remove_reaction(
        state: &Arc<AppState>,
        target_type: ReactionTarget,
        target_id: &str,
        emoji: &str,
        user_id: &str,
    ) -> Result<ReactionsResponse, AppError> {
        let mut reactions = state.forum_reactions.write().await;
        let pos = reactions
            .iter()
            .position(|r| {
                r.target_id == target_id
                    && r.target_type == target_type
                    && r.user_id == user_id
                    && r.emoji == emoji
            })
            .ok_or_else(|| AppError::NotFound("Reaction not found".to_string()))?;
        reactions.remove(pos);
        drop(reactions);
        Ok(Self::get_reactions(state, target_type, target_id, Some(user_id)).await)
    }

    // ─── Bookmarks ───────────────────────────────────────────────────────────

    pub async fn list_bookmarks(state: &Arc<AppState>, user_id: &str) -> Vec<Bookmark> {
        state
            .forum_bookmarks
            .read()
            .await
            .iter()
            .filter(|b| b.user_id == user_id)
            .cloned()
            .collect()
    }

    pub async fn add_bookmark(
        state: &Arc<AppState>,
        topic_id: &str,
        user_id: &str,
    ) -> Result<Bookmark, AppError> {
        // topic must exist
        {
            let topics = state.forum_topics.read().await;
            if !topics.iter().any(|t| t.id == topic_id) {
                return Err(AppError::NotFound(format!(
                    "Topic '{}' not found",
                    topic_id
                )));
            }
        }
        let mut bookmarks = state.forum_bookmarks.write().await;
        if bookmarks
            .iter()
            .any(|b| b.topic_id == topic_id && b.user_id == user_id)
        {
            return Err(AppError::BadRequest(
                "Topic already bookmarked".to_string(),
            ));
        }
        let bookmark = Bookmark {
            id: Uuid::new_v4().to_string(),
            user_id: user_id.to_string(),
            topic_id: topic_id.to_string(),
            created_at: Utc::now(),
        };
        bookmarks.push(bookmark.clone());
        Ok(bookmark)
    }

    pub async fn remove_bookmark(
        state: &Arc<AppState>,
        topic_id: &str,
        user_id: &str,
    ) -> Result<(), AppError> {
        let mut bookmarks = state.forum_bookmarks.write().await;
        let pos = bookmarks
            .iter()
            .position(|b| b.topic_id == topic_id && b.user_id == user_id)
            .ok_or_else(|| AppError::NotFound("Bookmark not found".to_string()))?;
        bookmarks.remove(pos);
        Ok(())
    }

    // ─── Reports ─────────────────────────────────────────────────────────────

    pub async fn create_report(
        state: &Arc<AppState>,
        req: CreateReportRequest,
        reporter_id: &str,
    ) -> Result<Report, AppError> {
        let report = Report {
            id: Uuid::new_v4().to_string(),
            reporter_id: reporter_id.to_string(),
            target_type: req.target_type,
            target_id: req.target_id,
            reason: req.reason,
            description: req.description,
            status: ReportStatus::Pending,
            moderator_id: None,
            moderator_note: None,
            created_at: Utc::now(),
            resolved_at: None,
        };
        state.forum_reports.write().await.push(report.clone());
        Ok(report)
    }

    pub async fn list_reports(
        state: &Arc<AppState>,
        query: ModerationReportQuery,
    ) -> (Vec<Report>, u64) {
        let page = query.page.unwrap_or(1).max(1);
        let per_page = query.per_page.unwrap_or(20).min(100);
        let reports = state.forum_reports.read().await;

        let filtered: Vec<&Report> = reports
            .iter()
            .filter(|r| {
                query
                    .status
                    .as_ref()
                    .map(|s| match s.as_str() {
                        "pending" => r.status == ReportStatus::Pending,
                        "resolved" => r.status == ReportStatus::Resolved,
                        "dismissed" => r.status == ReportStatus::Dismissed,
                        _ => true,
                    })
                    .unwrap_or(true)
            })
            .collect();

        let total = filtered.len() as u64;
        let start = ((page - 1) * per_page) as usize;
        let page_items: Vec<Report> = filtered
            .into_iter()
            .skip(start)
            .take(per_page as usize)
            .cloned()
            .collect();

        (page_items, total)
    }

    pub async fn resolve_report(
        state: &Arc<AppState>,
        id: &str,
        note: Option<String>,
        moderator_id: &str,
        actor_name: &str,
    ) -> Result<Report, AppError> {
        let report = {
            let mut reports = state.forum_reports.write().await;
            let report = reports
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Report '{}' not found", id)))?;
            report.status = ReportStatus::Resolved;
            report.moderator_id = Some(moderator_id.to_string());
            report.moderator_note = note;
            report.resolved_at = Some(Utc::now());
            report.clone()
        };
        Self::write_mod_log(
            state,
            "resolve_report",
            "report",
            id,
            moderator_id,
            actor_name,
            None,
        )
        .await;
        Ok(report)
    }

    pub async fn dismiss_report(
        state: &Arc<AppState>,
        id: &str,
        note: Option<String>,
        moderator_id: &str,
        actor_name: &str,
    ) -> Result<Report, AppError> {
        let report = {
            let mut reports = state.forum_reports.write().await;
            let report = reports
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or_else(|| AppError::NotFound(format!("Report '{}' not found", id)))?;
            report.status = ReportStatus::Dismissed;
            report.moderator_id = Some(moderator_id.to_string());
            report.moderator_note = note;
            report.resolved_at = Some(Utc::now());
            report.clone()
        };
        Self::write_mod_log(
            state,
            "dismiss_report",
            "report",
            id,
            moderator_id,
            actor_name,
            None,
        )
        .await;
        Ok(report)
    }

    // ─── Moderation Logs ─────────────────────────────────────────────────────

    pub async fn list_mod_logs(
        state: &Arc<AppState>,
        action_filter: Option<&str>,
        target_type_filter: Option<&str>,
        page: u64,
        per_page: u64,
    ) -> (Vec<ModerationLog>, u64) {
        let logs = state.forum_moderation_logs.read().await;
        let filtered: Vec<&ModerationLog> = logs
            .iter()
            .filter(|l| {
                action_filter
                    .map(|a| l.action.contains(a))
                    .unwrap_or(true)
            })
            .filter(|l| {
                target_type_filter
                    .map(|t| l.target_type == t)
                    .unwrap_or(true)
            })
            .collect();

        let total = filtered.len() as u64;
        let start = ((page - 1) * per_page) as usize;
        let items: Vec<ModerationLog> = filtered
            .into_iter()
            .rev()
            .skip(start)
            .take(per_page as usize)
            .cloned()
            .collect();
        (items, total)
    }

    async fn write_mod_log(
        state: &Arc<AppState>,
        action: &str,
        target_type: &str,
        target_id: &str,
        actor_id: &str,
        actor_name: &str,
        reason: Option<String>,
    ) {
        let log = ModerationLog {
            id: Uuid::new_v4().to_string(),
            action: action.to_string(),
            target_type: target_type.to_string(),
            target_id: target_id.to_string(),
            actor_id: actor_id.to_string(),
            actor_name: actor_name.to_string(),
            reason,
            created_at: Utc::now(),
        };
        state.forum_moderation_logs.write().await.push(log);
    }
}
