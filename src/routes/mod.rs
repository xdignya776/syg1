pub mod accounts;
pub mod admin;
pub mod blog;
pub mod contact;
pub mod gallery;
pub mod home;
pub mod search;
pub mod sitemap;

use axum::Router;
use sqlx::PgPool;
use std::sync::Arc;
use tera::Tera;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub templates: Arc<Tera>,
    pub upload_dir: String,
}

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .merge(home::routes())
        .merge(blog::routes())
        .merge(gallery::routes())
        .merge(accounts::routes())
        .merge(contact::routes())
        .merge(search::routes())
        .merge(admin::routes())
        .merge(sitemap::routes())
        .with_state(state)
}
