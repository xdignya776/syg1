use axum::{
    extract::State,
    response::{Html, Redirect},
    routing::get,
    Form, Router,
};
use serde::{Deserialize, Serialize};

use crate::routes::AppState;

#[derive(Serialize)]
struct ContactContext {
    title: String,
    success: bool,
    current_page: String,
    user: Option<()>,
}

#[derive(Deserialize)]
struct ContactForm {
    name: String,
    email: String,
    subject: String,
    message: String,
}

async fn contact_page(State(state): State<AppState>) -> Html<String> {
    let ctx = ContactContext {
        title: "Επικοινωνία — Συγκομιδή".into(),
        success: false,
        current_page: "contact".into(),
        user: None,
    };
    let rendered = state.templates.render("contact/index.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn contact_post(
    State(state): State<AppState>,
    Form(form): Form<ContactForm>,
) -> Redirect {
    sqlx::query(
        "INSERT INTO contacts (name, email, subject, message) VALUES ($1, $2, $3, $4)"
    )
    .bind(&form.name)
    .bind(&form.email)
    .bind(&form.subject)
    .bind(&form.message)
    .execute(&state.db)
    .await
    .unwrap();

    Redirect::to("/contact?success=1")
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/contact", get(contact_page).post(contact_post))
}
