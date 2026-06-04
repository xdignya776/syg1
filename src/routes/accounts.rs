use axum::{
    extract::State,
    response::{Html, IntoResponse, Redirect},
    routing::get,
    Form, Router,
};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use uuid::Uuid;

use crate::routes::AppState;

#[derive(Serialize)]
struct AccountsContext {
    title: String,
    user: Option<UserView>,
    current_page: String,
}

#[derive(Serialize)]
struct UserView {
    id: Uuid,
    username: String,
    email: String,
    is_admin: bool,
    avatar_url: Option<String>,
}

#[derive(Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

#[derive(Deserialize)]
struct RegisterForm {
    username: String,
    email: String,
    password: String,
    confirm_password: String,
}

#[derive(Serialize)]
struct LoginContext {
    title: String,
    error: Option<String>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct RegisterContext {
    title: String,
    error: Option<String>,
    current_page: String,
    user: Option<()>,
}

async fn get_user_view(session: &Session) -> Option<UserView> {
    let user_id: Option<Uuid> = session.get("user_id").await.ok()?;
    let username: Option<String> = session.get("username").await.ok()?;
    let email: Option<String> = session.get("email").await.ok()?;
    let is_admin: Option<bool> = session.get("is_admin").await.ok()?;
    let avatar_url: Option<Option<String>> = session.get("avatar_url").await.ok()?;

    Some(UserView {
        id: user_id?,
        username: username?,
        email: email?,
        is_admin: is_admin?,
        avatar_url: avatar_url.unwrap_or(None),
    })
}

async fn accounts_page(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_user_view(&session).await;

    let ctx = AccountsContext {
        title: "Λογαριασμός — Συγκομιδή".into(),
        user,
        current_page: "accounts".into(),
    };

    let rendered = state.templates.render("accounts/index.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn login_page(State(state): State<AppState>) -> Html<String> {
    let ctx = LoginContext {
        title: "Σύνδεση — Συγκομιδή".into(),
        error: None,
        current_page: "accounts".into(),
        user: None,
    };
    let rendered = state.templates.render("accounts/login.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn login_post(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<LoginForm>,
) -> impl IntoResponse {
    let user = sqlx::query_as::<_, crate::models::User>(
        "SELECT * FROM users WHERE username = $1"
    )
    .bind(&form.username)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let user = match user {
        Some(u) => u,
        None => {
            let ctx = LoginContext {
                title: "Σύνδεση — Συγκομιδή".into(),
                error: Some("Λάθος όνομα χρήστη ή κωδικός.".into()),
                current_page: "accounts".into(),
                user: None,
            };
            let rendered = state.templates.render("accounts/login.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    let parsed_hash = PasswordHash::new(&user.password_hash).unwrap();
    let valid = Argon2::default().verify_password(form.password.as_bytes(), &parsed_hash).is_ok();

    if !valid {
        let ctx = LoginContext {
            title: "Σύνδεση — Συγκομιδή".into(),
            error: Some("Λάθος όνομα χρήστη ή κωδικός.".into()),
            current_page: "accounts".into(),
            user: None,
        };
        let rendered = state.templates.render("accounts/login.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
        return Html(rendered);
    }

    session.insert("user_id", user.id).await.unwrap();
    session.insert("username", &user.username).await.unwrap();
    session.insert("email", &user.email).await.unwrap();
    session.insert("is_admin", user.is_admin).await.unwrap();

    Html(r#"<script>window.location.href='/accounts';</script>"#.into())
}

async fn register_page(State(state): State<AppState>) -> Html<String> {
    let ctx = RegisterContext {
        title: "Εγγραφή — Συγκομιδή".into(),
        error: None,
        current_page: "accounts".into(),
        user: None,
    };
    let rendered = state.templates.render("accounts/register.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn register_post(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<RegisterForm>,
) -> impl IntoResponse {
    if form.password != form.confirm_password {
        let ctx = RegisterContext {
            title: "Εγγραφή — Συγκομιδή".into(),
            error: Some("Οι κωδικοί δεν ταιριάζουν.".into()),
            current_page: "accounts".into(),
            user: None,
        };
        let rendered = state.templates.render("accounts/register.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
        return Html(rendered);
    }

    let existing: Option<i64> = sqlx::query_scalar(
        "SELECT COUNT(*) FROM users WHERE username = $1 OR email = $2"
    )
    .bind(&form.username)
    .bind(&form.email)
    .fetch_one(&state.db)
    .await
    .ok();

    if existing.unwrap_or(0) > 0 {
        let ctx = RegisterContext {
            title: "Εγγραφή — Συγκομιδή".into(),
            error: Some("Το όνομα χρήστη ή το email υπάρχει ήδη.".into()),
            current_page: "accounts".into(),
            user: None,
        };
        let rendered = state.templates.render("accounts/register.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
        return Html(rendered);
    }

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(form.password.as_bytes(), &salt).unwrap().to_string();

    let user = sqlx::query_as::<_, crate::models::User>(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING *"
    )
    .bind(&form.username)
    .bind(&form.email)
    .bind(&hash)
    .fetch_one(&state.db)
    .await
    .unwrap();

    session.insert("user_id", user.id).await.unwrap();
    session.insert("username", &user.username).await.unwrap();
    session.insert("email", &user.email).await.unwrap();
    session.insert("is_admin", false).await.unwrap();

    Html(r#"<script>window.location.href='/accounts';</script>"#.into())
}

async fn logout(session: Session) -> Redirect {
    session.clear().await;
    Redirect::to("/")
}

async fn profile_page(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_user_view(&session).await;

    match user {
        Some(u) => {
            let ctx = AccountsContext {
                title: "Προφίλ — Συγκομιδή".into(),
                user: Some(u),
                current_page: "accounts".into(),
            };
            let rendered = state.templates.render("accounts/profile.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            Html(rendered)
        }
        None => {
            let ctx = serde_json::json!({"title": "Σύνδεση — Συγκομιδή", "current_page": "accounts", "user": None::<()>});
            let rendered = state.templates.render("accounts/login.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            Html(rendered)
        }
    }
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/accounts", get(accounts_page))
        .route("/accounts/login", get(login_page).post(login_post))
        .route("/accounts/register", get(register_page).post(register_post))
        .route("/accounts/logout", get(logout))
        .route("/accounts/profile", get(profile_page))
}
