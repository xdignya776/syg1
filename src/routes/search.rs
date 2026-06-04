use axum::{
    extract::{Query, State},
    response::Html,
    routing::get,
    Router,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::routes::AppState;

#[derive(Deserialize)]
struct SearchParams {
    q: String,
}

#[derive(Serialize)]
struct SearchContext {
    title: String,
    query: String,
    posts: Vec<SearchResult>,
    albums: Vec<SearchResult>,
    photos: Vec<SearchResult>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct SearchResult {
    id: Uuid,
    title: String,
    url: String,
    description: Option<String>,
    image_url: Option<String>,
}

async fn search_page(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Html<String> {
    let query = format!("%{}%", params.q);

    let blog_posts = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts WHERE title ILIKE $1 OR body ILIKE $1 ORDER BY created_at DESC LIMIT 10"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let album_results = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE title ILIKE $1 OR description ILIKE $1 ORDER BY created_at DESC LIMIT 10"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let photo_results = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT * FROM photos WHERE caption ILIKE $1 OR description ILIKE $1 ORDER BY uploaded_at DESC LIMIT 10"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let posts: Vec<SearchResult> = blog_posts.iter().map(|p| SearchResult {
        id: p.id,
        title: p.title.clone(),
        url: format!("/blog/{}", p.id),
        description: None,
        image_url: p.cover_image_url.clone(),
    }).collect();

    let albums: Vec<SearchResult> = album_results.iter().map(|a| SearchResult {
        id: a.id,
        title: a.title.clone(),
        url: format!("/gallery/{}", a.id),
        description: a.description.clone(),
        image_url: a.cover_image_url.clone(),
    }).collect();

    let photos: Vec<SearchResult> = photo_results.iter().map(|p| SearchResult {
        id: p.id,
        title: p.caption.clone().unwrap_or_else(|| "Φωτογραφία".into()),
        url: format!("/gallery/photo/{}", p.id),
        description: p.description.clone(),
        image_url: Some(p.image_url.clone()),
    }).collect();

    let ctx = SearchContext {
        title: format!("Αναζήτηση: {} — Συγκομιδή", params.q),
        query: params.q,
        posts,
        albums,
        photos,
        current_page: "search".into(),
        user: None,
    };

    let rendered = state.templates.render("search/index.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn autocomplete(
    State(state): State<AppState>,
    Query(params): Query<SearchParams>,
) -> Html<String> {
    let query = format!("%{}%", params.q);

    let posts = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts WHERE title ILIKE $1 ORDER BY created_at DESC LIMIT 5"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let albums = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE title ILIKE $1 ORDER BY created_at DESC LIMIT 5"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let photos = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT * FROM photos WHERE caption ILIKE $1 ORDER BY uploaded_at DESC LIMIT 5"
    )
    .bind(&query)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let ctx = serde_json::json!({
        "posts": posts.iter().map(|p| serde_json::json!({
            "title": p.title,
            "url": format!("/blog/{}", p.id),
            "image_url": p.cover_image_url,
        })).collect::<Vec<_>>(),
        "albums": albums.iter().map(|a| serde_json::json!({
            "title": a.title,
            "url": format!("/gallery/{}", a.id),
            "image_url": a.cover_image_url,
        })).collect::<Vec<_>>(),
        "photos": photos.iter().map(|p| serde_json::json!({
            "title": p.caption.as_deref().unwrap_or("Φωτογραφία"),
            "url": format!("/gallery/photo/{}", p.id),
            "image_url": p.image_url,
        })).collect::<Vec<_>>(),
    });

    let rendered = state.templates.render("partials/search_results.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/search", get(search_page))
        .route("/search/autocomplete", get(autocomplete))
}
