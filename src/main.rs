mod config;
mod middleware;
mod models;
mod routes;

use axum::serve;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tera::Tera;
use tokio::net::TcpListener;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    services::ServeDir,
    trace::TraceLayer,
};
use tower_sessions::{MemoryStore, SessionManagerLayer};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cfg = config::Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.database_url)
        .await
        .expect("Failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let mut tera = Tera::new("src/templates/**/*.html").expect("Failed to load templates");
    tera.autoescape_on(Vec::new());

    let state = routes::AppState {
        db: pool,
        templates: Arc::new(tera),
        upload_dir: cfg.upload_dir.clone(),
    };

    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(false)
        .with_name("sygkomidh_session");

    let app = routes::create_router(state)
        .layer(CatchPanicLayer::new())
        .layer(CompressionLayer::new())
        .layer(session_layer)
        .layer(TraceLayer::new_for_http())
        .nest_service("/static", ServeDir::new("static"))
        .nest_service("/uploads", ServeDir::new(&cfg.upload_dir));

    let listener = TcpListener::bind(cfg.socket_addr())
        .await
        .expect("Failed to bind address");

    tracing::info!("Server running on {}", listener.local_addr().unwrap());

    serve(listener, app).await.expect("Server failed");
}
