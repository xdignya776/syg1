use axum::{extract::State, response::Html, routing::get, Router};

use crate::routes::AppState;
use serde::Serialize;

#[derive(Serialize)]
struct HomeContext {
    title: String,
    hero_image: Option<String>,
    hero_text: String,
    hero_font: String,
    hero_text_color: String,
    hero_font_size: String,
    latest_posts: Vec<PostSummary>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct PostSummary {
    id: uuid::Uuid,
    title: String,
    cover_image_url: Option<String>,
    created_at: String,
}

async fn home_page(State(state): State<AppState>) -> Html<String> {
    let hero = sqlx::query_as::<_, crate::models::HomeImage>(
        "SELECT * FROM home_images WHERE is_active = TRUE LIMIT 1"
    )
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let posts = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts ORDER BY created_at DESC LIMIT 3"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let ctx = HomeContext {
        title: "Συγκομιδή — Αρχική".into(),
        hero_image: hero.as_ref().map(|h| h.image_url.clone()),
        hero_text: hero.as_ref().and_then(|h| h.hero_text.clone()).unwrap_or_else(|| "ΑΝΑΣΤΑΣΙΟΣ ΕΠΙΣΚΕΠΤΗΣ".into()),
        hero_font: hero.as_ref().and_then(|h| h.hero_font.clone()).unwrap_or_else(|| "crimson-pro".into()),
        hero_text_color: hero.as_ref().and_then(|h| h.hero_text_color.clone()).unwrap_or_else(|| "#ffffff".into()),
        hero_font_size: hero.as_ref().and_then(|h| h.hero_font_size.clone()).unwrap_or_else(|| "3.5rem".into()),
        latest_posts: posts.iter().map(|p| PostSummary {
            id: p.id,
            title: p.title.clone(),
            cover_image_url: p.cover_image_url.clone(),
            created_at: p.created_at.format("%d/%m/%Y").to_string(),
        }).collect(),
        current_page: "home".into(),
        user: None,
    };

    let rendered = state.templates.render("home/index.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn about_page(State(state): State<AppState>) -> Html<String> {
    let ctx = serde_json::json!({
        "title": "Σχετικά — Συγκομιδή",
        "current_page": "about",
        "user": None::<()>,
    });
    let rendered = state.templates.render("home/about.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn privacy_page(State(state): State<AppState>) -> Html<String> {
    let ctx = serde_json::json!({
        "title": "Πολιτική Απορρήτου — Συγκομιδή",
        "current_page": "privacy",
        "user": None::<()>,
    });
    let rendered = state.templates.render("home/privacy.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn terms_page(State(state): State<AppState>) -> Html<String> {
    let ctx = serde_json::json!({
        "title": "Όροι Χρήσης — Συγκομιδή",
        "current_page": "terms",
        "user": None::<()>,
    });
    let rendered = state.templates.render("home/terms.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(home_page))
        .route("/about", get(about_page))
        .route("/privacy", get(privacy_page))
        .route("/terms", get(terms_page))
}
