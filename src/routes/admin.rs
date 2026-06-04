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
struct AdminDashboardContext {
    title: String,
    user: Option<AdminUser>,
    stats: DashboardStats,
    current_page: String,
}

#[derive(Serialize)]
struct AdminUser {
    id: Uuid,
    username: String,
    is_admin: bool,
}

#[derive(Serialize)]
struct DashboardStats {
    total_posts: i64,
    total_albums: i64,
    total_photos: i64,
    total_contacts: i64,
    unread_contacts: i64,
    total_comments: i64,
}

#[derive(Serialize)]
struct AdminListContext<T: Serialize> {
    title: String,
    items: Vec<T>,
    user: Option<AdminUser>,
    current_page: String,
}

#[derive(Serialize)]
struct PostItem {
    id: Uuid,
    title: String,
    created_at: String,
}

#[derive(Serialize)]
struct AlbumListItem {
    id: Uuid,
    title: String,
    gallery_type: String,
    created_at: String,
}

#[derive(Serialize)]
struct ContactItem {
    id: Uuid,
    name: String,
    email: String,
    subject: String,
    is_read: bool,
    created_at: String,
}

#[derive(Serialize)]
struct PhotoItem {
    id: Uuid,
    image_url: String,
    caption: Option<String>,
}

#[derive(Deserialize)]
struct PostForm {
    title: String,
    body: String,
    youtube_url: Option<String>,
}

#[derive(Deserialize)]
struct AlbumForm {
    title: String,
    description: Option<String>,
    decade_id: Option<Uuid>,
    gallery_type: String,
}

async fn get_admin_user(session: &Session) -> Option<AdminUser> {
    let id: Option<Uuid> = session.get("user_id").await.unwrap_or(None);
    let username: Option<String> = session.get("username").await.unwrap_or(None);
    let is_admin: Option<bool> = session.get("is_admin").await.unwrap_or(None);
    match (id, username, is_admin) {
        (Some(id), Some(username), Some(true)) => Some(AdminUser { id, username, is_admin: true }),
        _ => None,
    }
}

async fn dashboard(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;

    let total_posts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts").fetch_one(&state.db).await.unwrap_or(0);
    let total_albums: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM albums").fetch_one(&state.db).await.unwrap_or(0);
    let total_photos: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM photos").fetch_one(&state.db).await.unwrap_or(0);
    let total_contacts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM contacts").fetch_one(&state.db).await.unwrap_or(0);
    let unread_contacts: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM contacts WHERE is_read = FALSE").fetch_one(&state.db).await.unwrap_or(0);
    let total_comments: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM comments").fetch_one(&state.db).await.unwrap_or(0);

    let stats = DashboardStats {
        total_posts,
        total_albums,
        total_photos,
        total_contacts,
        unread_contacts,
        total_comments,
    };

    let ctx = AdminDashboardContext {
        title: "Διαχείριση — Συγκομιδή".into(),
        user,
        stats,
        current_page: "admin".into(),
    };

    let rendered = state.templates.render("admin/dashboard.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn posts_list(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;
    let posts = sqlx::query_as::<_, crate::models::Post>("SELECT * FROM posts ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let items: Vec<PostItem> = posts.iter().map(|p| PostItem {
        id: p.id,
        title: p.title.clone(),
        created_at: p.created_at.format("%d/%m/%Y").to_string(),
    }).collect();

    let ctx = serde_json::json!({
        "title": "Δημοσιεύσεις — Διαχείριση",
        "items": items,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/posts_list.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn posts_new(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;
    let ctx = serde_json::json!({
        "title": "Νέα δημοσίευση — Διαχείριση",
        "item": None::<()>,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/posts_form.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn posts_create(
    State(state): State<AppState>,
    session: Session,
    Form(form): Form<PostForm>,
) -> Redirect {
    let user_id: Option<Uuid> = session.get("user_id").await.unwrap_or(None);

    sqlx::query(
        "INSERT INTO posts (title, body, youtube_url, author_id) VALUES ($1, $2, $3, $4)"
    )
    .bind(&form.title)
    .bind(&form.body)
    .bind(&form.youtube_url)
    .bind(user_id)
    .execute(&state.db)
    .await
    .unwrap();

    Redirect::to("/admin/posts")
}

async fn posts_edit(State(state): State<AppState>, session: Session, Path(id): Path<Uuid>) -> Html<String> {
    let user = get_admin_user(&session).await;
    let post = sqlx::query_as::<_, crate::models::Post>("SELECT * FROM posts WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await
        .unwrap_or(None)
        .unwrap();

    let ctx = serde_json::json!({
        "title": "Επεξεργασία δημοσίευσης — Διαχείριση",
        "item": post,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/posts_form.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn posts_update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Form(form): Form<PostForm>,
) -> Redirect {
    sqlx::query("UPDATE posts SET title = $1, body = $2, youtube_url = $3 WHERE id = $4")
        .bind(&form.title)
        .bind(&form.body)
        .bind(&form.youtube_url)
        .bind(id)
        .execute(&state.db)
        .await
        .unwrap();

    Redirect::to("/admin/posts")
}

async fn posts_delete(State(state): State<AppState>, Path(id): Path<Uuid>) -> Redirect {
    sqlx::query("DELETE FROM posts WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .unwrap();

    Redirect::to("/admin/posts")
}

async fn albums_list(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;
    let albums = sqlx::query_as::<_, crate::models::Album>("SELECT * FROM albums ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let items: Vec<AlbumListItem> = albums.iter().map(|a| AlbumListItem {
        id: a.id,
        title: a.title.clone(),
        gallery_type: a.gallery_type.clone(),
        created_at: a.created_at.format("%d/%m/%Y").to_string(),
    }).collect();

    let ctx = serde_json::json!({
        "title": "Άλμπουμ — Διαχείριση",
        "items": items,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/albums_list.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn albums_new(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;
    let decades = sqlx::query_as::<_, crate::models::Decade>("SELECT * FROM decades ORDER BY start_year DESC")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let ctx = serde_json::json!({
        "title": "Νέο άλμπουμ — Διαχείριση",
        "item": None::<()>,
        "decades": decades,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/albums_form.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn albums_create(State(state): State<AppState>, Form(form): Form<AlbumForm>) -> Redirect {
    sqlx::query(
        "INSERT INTO albums (title, description, decade_id, gallery_type) VALUES ($1, $2, $3, $4)"
    )
    .bind(&form.title)
    .bind(&form.description)
    .bind(form.decade_id)
    .bind(&form.gallery_type)
    .execute(&state.db)
    .await
    .unwrap();

    Redirect::to("/admin/albums")
}

async fn albums_delete(State(state): State<AppState>, Path(id): Path<Uuid>) -> Redirect {
    sqlx::query("DELETE FROM albums WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .unwrap();

    Redirect::to("/admin/albums")
}

async fn contacts_list(State(state): State<AppState>, session: Session) -> Html<String> {
    let user = get_admin_user(&session).await;
    let contacts = sqlx::query_as::<_, crate::models::Contact>("SELECT * FROM contacts ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let items: Vec<ContactItem> = contacts.iter().map(|c| ContactItem {
        id: c.id,
        name: c.name.clone(),
        email: c.email.clone(),
        subject: c.subject.clone(),
        is_read: c.is_read,
        created_at: c.created_at.format("%d/%m/%Y %H:%M").to_string(),
    }).collect();

    let ctx = serde_json::json!({
        "title": "Μηνύματα — Διαχείριση",
        "items": items,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/contacts_list.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn contact_mark_read(State(state): State<AppState>, Path(id): Path<Uuid>) -> Redirect {
    sqlx::query("UPDATE contacts SET is_read = TRUE WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .unwrap();

    Redirect::to("/admin/contacts")
}

async fn albums_photos(State(state): State<AppState>, session: Session, Path(album_id): Path<Uuid>) -> Html<String> {
    let user = get_admin_user(&session).await;
    let photos = sqlx::query_as::<_, crate::models::Photo>("SELECT * FROM photos WHERE album_id = $1 ORDER BY order_num ASC")
        .bind(album_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let items: Vec<PhotoItem> = photos.iter().map(|p| PhotoItem {
        id: p.id,
        image_url: p.image_url.clone(),
        caption: p.caption.clone(),
    }).collect();

    let ctx = serde_json::json!({
        "title": "Φωτογραφίες — Διαχείριση",
        "items": items,
        "user": user,
        "current_page": "admin",
    });
    let rendered = state.templates.render("admin/photos_list.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/admin", get(dashboard))
        .route("/admin/posts", get(posts_list))
        .route("/admin/posts/new", get(posts_new).post(posts_create))
        .route("/admin/posts/{id}", get(posts_edit))
        .route("/admin/posts/{id}/edit", post(posts_update))
        .route("/admin/posts/{id}/delete", get(posts_delete))
        .route("/admin/albums", get(albums_list))
        .route("/admin/albums/new", get(albums_new).post(albums_create))
        .route("/admin/albums/{id}/delete", get(albums_delete))
        .route("/admin/albums/{id}/photos", get(albums_photos))
        .route("/admin/contacts", get(contacts_list))
        .route("/admin/contacts/{id}/read", get(contact_mark_read))
}
