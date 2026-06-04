use axum::{
    extract::{Path, State},
    response::{Html, Redirect},
    routing::{get, post},
    Form, Router,
};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use uuid::Uuid;

use crate::routes::AppState;

#[derive(Serialize)]
struct BlogIndexContext {
    title: String,
    posts: Vec<BlogPostItem>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct BlogPostItem {
    id: Uuid,
    title: String,
    cover_image_url: Option<String>,
    audio_url: Option<String>,
    youtube_url: Option<String>,
    author: Option<String>,
    created_at: String,
}

#[derive(Serialize)]
struct BlogDetailContext {
    title: String,
    post: BlogPostFull,
    comments: Vec<CommentItem>,
    related_posts: Vec<BlogPostItem>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct BlogPostFull {
    id: Uuid,
    title: String,
    body: String,
    cover_image_url: Option<String>,
    audio_url: Option<String>,
    youtube_url: Option<String>,
    youtube_embed_url: Option<String>,
    author: Option<String>,
    created_at: String,
}

#[derive(Serialize, Clone)]
struct CommentItem {
    id: Uuid,
    author_name: String,
    body: String,
    created_at: String,
    parent_id: Option<Uuid>,
    replies: Vec<CommentItem>,
}

#[derive(Deserialize)]
struct CommentForm {
    body: String,
    author_name: Option<String>,
    parent_id: Option<Uuid>,
}

async fn blog_index(State(state): State<AppState>) -> Html<String> {
    let posts = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut posts_items = Vec::new();
    for p in &posts {
        let author: Option<String> = sqlx::query_scalar("SELECT username FROM users WHERE id = $1")
            .bind(p.author_id)
            .fetch_optional(&state.db)
            .await
            .unwrap_or(None);
        posts_items.push(BlogPostItem {
            id: p.id,
            title: p.title.clone(),
            cover_image_url: p.cover_image_url.clone(),
            audio_url: p.audio_url.clone(),
            youtube_url: p.youtube_url.clone(),
            author,
            created_at: p.created_at.format("%d/%m/%Y").to_string(),
        });
    }

    let ctx = BlogIndexContext {
        title: "Ιστολόγιο — Συγκομιδή".into(),
        posts: posts_items,
        current_page: "blog".into(),
        user: None,
    };

    let rendered = state
        .templates
        .render("blog/index.html", &tera::Context::from_serialize(&ctx).unwrap())
        .unwrap();
    Html(rendered)
}

fn get_youtube_embed_url(url: &str) -> Option<String> {
    let patterns = [
        "youtube.com/watch?v=",
        "youtu.be/",
        "youtube.com/embed/",
    ];
    for pattern in &patterns {
        if let Some(pos) = url.find(pattern) {
            let id_start = pos + pattern.len();
            let id_end = url[id_start..].find(|c: char| c == '&' || c == '?' || c == ' ').unwrap_or(url[id_start..].len());
            let video_id = &url[id_start..id_start + id_end];
            return Some(format!("https://www.youtube.com/embed/{}", video_id));
        }
    }
    None
}

fn build_comment_tree(comments: &[crate::models::Comment]) -> Vec<CommentItem> {
    let items: Vec<CommentItem> = comments
        .iter()
        .map(|c| CommentItem {
            id: c.id,
            author_name: c.author_name.clone().unwrap_or_else(|| "Ανώνυμος".into()),
            body: c.body.clone(),
            created_at: c.created_at.format("%d/%m/%Y %H:%M").to_string(),
            parent_id: c.parent_id,
            replies: Vec::new(),
        })
        .collect();

    let mut tree: Vec<CommentItem> = items.iter().filter(|c| c.parent_id.is_none()).cloned().collect();

    for item in &mut tree {
        add_replies(&mut item.replies, &items, item.id);
    }

    tree
}

fn add_replies(replies: &mut Vec<CommentItem>, all: &[CommentItem], parent_id: Uuid) {
    let children: Vec<CommentItem> = all.iter().filter(|c| c.parent_id == Some(parent_id)).cloned().collect();
    for mut child in children {
        add_replies(&mut child.replies, all, child.id);
        replies.push(child);
    }
}

async fn blog_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Html<String> {
    let post = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let post = match post {
        Some(p) => p,
        None => {
            let ctx = serde_json::json!({ "title": "404 — Συγκομιδή", "current_page": "blog", "user": None::<()> });
            let rendered = state.templates.render("error.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    let author: Option<String> = sqlx::query_scalar("SELECT username FROM users WHERE id = $1")
        .bind(post.author_id)
        .fetch_optional(&state.db)
        .await
        .unwrap_or(None);

    let youtube_embed = post.youtube_url.as_ref().and_then(|u| get_youtube_embed_url(u));

    let comments = sqlx::query_as::<_, crate::models::Comment>(
        "SELECT * FROM comments WHERE post_id = $1 ORDER BY created_at ASC"
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let comment_tree = build_comment_tree(&comments);

    let related = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts WHERE id != $1 ORDER BY created_at DESC LIMIT 3"
    )
    .bind(id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let related_posts: Vec<BlogPostItem> = related
        .iter()
        .map(|p| BlogPostItem {
            id: p.id,
            title: p.title.clone(),
            cover_image_url: p.cover_image_url.clone(),
            audio_url: p.audio_url.clone(),
            youtube_url: p.youtube_url.clone(),
            author: None,
            created_at: p.created_at.format("%d/%m/%Y").to_string(),
        })
        .collect();

    let full_post = BlogPostFull {
        id: post.id,
        title: post.title,
        body: post.body,
        cover_image_url: post.cover_image_url,
        audio_url: post.audio_url,
        youtube_url: post.youtube_url,
        youtube_embed_url: youtube_embed,
        author,
        created_at: post.created_at.format("%d/%m/%Y").to_string(),
    };

    let ctx = BlogDetailContext {
        title: format!("{} — Συγκομιδή", full_post.title),
        post: full_post,
        comments: comment_tree,
        related_posts,
        current_page: "blog".into(),
        user: None,
    };

    let rendered = state
        .templates
        .render("blog/detail.html", &tera::Context::from_serialize(&ctx).unwrap())
        .unwrap();
    Html(rendered)
}

async fn add_comment(
    State(state): State<AppState>,
    Path(post_id): Path<Uuid>,
    session: Session,
    Form(form): Form<CommentForm>,
) -> Redirect {
    let user_id: Option<Uuid> = session.get("user_id").await.unwrap_or(None);
    let author_name = if user_id.is_some() {
        None
    } else {
        Some(form.author_name.unwrap_or_else(|| "Ανώνυμος".into()))
    };

    sqlx::query(
        "INSERT INTO comments (post_id, parent_id, author_name, user_id, body) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(post_id)
    .bind(form.parent_id)
    .bind(&author_name)
    .bind(user_id)
    .bind(&form.body)
    .execute(&state.db)
    .await
    .unwrap();

    Redirect::to(&format!("/blog/{}", post_id))
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/blog", get(blog_index))
        .route("/blog/{id}", get(blog_detail))
        .route("/blog/{id}/comments", post(add_comment))
}
