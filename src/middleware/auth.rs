use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Redirect, Response},
};
use tower_sessions::Session;

pub async fn require_auth(session: Session, request: Request, next: Next) -> Response {
    if session.get::<uuid::Uuid>("user_id").await.unwrap_or(None).is_none() {
        return Redirect::to("/accounts/login").into_response();
    }
    next.run(request).await
}

pub async fn require_admin(session: Session, request: Request, next: Next) -> Response {
    let is_admin = session.get::<bool>("is_admin").await.unwrap_or(None).unwrap_or(false);
    if !is_admin {
        return (StatusCode::FORBIDDEN, "Δεν έχετε πρόσβαση".to_string()).into_response();
    }
    next.run(request).await
}
