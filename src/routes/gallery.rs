use axum::{
    extract::{Path, State},
    response::{Html, Redirect},
    routing::get,
    Router,
};
use serde::Serialize;
use uuid::Uuid;

use crate::routes::AppState;

#[derive(Serialize)]
struct GalleryContext {
    title: String,
    current_page: String,
    user: Option<()>,
    albums: Vec<AlbumItem>,
    decades: Vec<DecadeItem>,
}

#[derive(Serialize)]
struct AlbumItem {
    id: Uuid,
    title: String,
    description: Option<String>,
    cover_image_url: Option<String>,
    photo_count: i64,
    decade_label: Option<String>,
}

#[derive(Serialize)]
struct DecadeItem {
    id: Uuid,
    label: String,
    start_year: i32,
    end_year: i32,
}

#[derive(Serialize)]
struct AlbumDetailContext {
    title: String,
    album: AlbumFull,
    photos: Vec<PhotoItem>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct AlbumFull {
    id: Uuid,
    title: String,
    description: Option<String>,
}

#[derive(Serialize)]
struct PhotoItem {
    id: Uuid,
    image_url: String,
    thumbnail_url: Option<String>,
    caption: Option<String>,
    description: Option<String>,
    raw_url: Option<String>,
}

#[derive(Serialize)]
struct YearContext {
    title: String,
    decades: Vec<DecadeYears>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct DecadeYears {
    decade_label: String,
    years: Vec<i32>,
}

#[derive(Serialize)]
struct YearPhotosContext {
    title: String,
    year: i32,
    decade_label: String,
    photos: Vec<PhotoItem>,
    current_page: String,
    user: Option<()>,
}

#[derive(Serialize)]
struct PhotoDetailContext {
    title: String,
    photo: PhotoItem,
    album_title: String,
    album_id: Uuid,
    current_page: String,
    user: Option<()>,
}

async fn gallery_redirect() -> Redirect {
    Redirect::to("/gallery/photographs")
}

async fn photographs_gallery(State(state): State<AppState>) -> Html<String> {
    let albums = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE gallery_type = 'photographs' ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let decades = sqlx::query_as::<_, crate::models::Decade>(
        "SELECT * FROM decades ORDER BY start_year DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut album_items = Vec::new();
    for a in albums {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM photos WHERE album_id = $1")
            .bind(a.id)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0);

        let decade_label: Option<String> = if let Some(did) = a.decade_id {
            sqlx::query_scalar("SELECT label FROM decades WHERE id = $1")
                .bind(did)
                .fetch_optional(&state.db)
                .await
                .unwrap_or(None)
        } else {
            None
        };

        album_items.push(AlbumItem {
            id: a.id,
            title: a.title,
            description: a.description,
            cover_image_url: a.cover_image_url,
            photo_count: count,
            decade_label,
        });
    }

    let decade_items: Vec<DecadeItem> = decades.iter().map(|d| DecadeItem {
        id: d.id,
        label: d.label.clone(),
        start_year: d.start_year,
        end_year: d.end_year,
    }).collect();

    let ctx = GalleryContext {
        title: "Φωτογραφίες — Συγκομιδή".into(),
        current_page: "gallery".into(),
        user: None,
        albums: album_items,
        decades: decade_items,
    };

    let rendered = state.templates.render("gallery/photographs.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn images_gallery(State(state): State<AppState>) -> Html<String> {
    let albums = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE gallery_type = 'images' ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let decades = sqlx::query_as::<_, crate::models::Decade>(
        "SELECT * FROM decades ORDER BY start_year DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut album_items = Vec::new();
    for a in albums {
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM photos WHERE album_id = $1")
            .bind(a.id)
            .fetch_one(&state.db)
            .await
            .unwrap_or(0);

        let decade_label: Option<String> = if let Some(did) = a.decade_id {
            sqlx::query_scalar("SELECT label FROM decades WHERE id = $1")
                .bind(did)
                .fetch_optional(&state.db)
                .await
                .unwrap_or(None)
        } else {
            None
        };

        album_items.push(AlbumItem {
            id: a.id,
            title: a.title,
            description: a.description,
            cover_image_url: a.cover_image_url,
            photo_count: count,
            decade_label,
        });
    }

    let decade_items: Vec<DecadeItem> = decades.iter().map(|d| DecadeItem {
        id: d.id,
        label: d.label.clone(),
        start_year: d.start_year,
        end_year: d.end_year,
    }).collect();

    let ctx = GalleryContext {
        title: "Εικόνες — Συγκομιδή".into(),
        current_page: "gallery".into(),
        user: None,
        albums: album_items,
        decades: decade_items,
    };

    let rendered = state.templates.render("gallery/images.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn album_detail(State(state): State<AppState>, Path(album_id): Path<Uuid>) -> Html<String> {
    let album = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE id = $1"
    )
    .bind(album_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let album = match album {
        Some(a) => a,
        None => {
            let ctx = serde_json::json!({"title": "Δεν βρέθηκε — Συγκομιδή", "current_page": "gallery", "user": None::<()>});
            let rendered = state.templates.render("error.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    let photos = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT * FROM photos WHERE album_id = $1 ORDER BY order_num ASC, uploaded_at DESC"
    )
    .bind(album_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let photo_items: Vec<PhotoItem> = photos.iter().map(|p| PhotoItem {
        id: p.id,
        image_url: p.image_url.clone(),
        thumbnail_url: p.thumbnail_url.clone(),
        caption: p.caption.clone(),
        description: p.description.clone(),
        raw_url: p.raw_url.clone(),
    }).collect();

    let ctx = AlbumDetailContext {
        title: format!("{} — Συγκομιδή", album.title),
        album: AlbumFull { id: album.id, title: album.title, description: album.description },
        photos: photo_items,
        current_page: "gallery".into(),
        user: None,
    };

    let rendered = state.templates.render("gallery/album_detail.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn decade_years(State(state): State<AppState>, Path(decade_id): Path<Uuid>) -> Html<String> {
    let decade = sqlx::query_as::<_, crate::models::Decade>(
        "SELECT * FROM decades WHERE id = $1"
    )
    .bind(decade_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let decade = match decade {
        Some(d) => d,
        None => {
            let ctx = serde_json::json!({"title": "Δεν βρέθηκε — Συγκομιδή", "current_page": "gallery", "user": None::<()>});
            let rendered = state.templates.render("error.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    #[derive(sqlx::FromRow)]
    struct YearRow { year: i32 }

    let years = sqlx::query_as::<_, YearRow>(
        "SELECT DISTINCT EXTRACT(YEAR FROM p.uploaded_at)::int AS year
         FROM photos p JOIN albums a ON p.album_id = a.id
         WHERE a.decade_id = $1 ORDER BY year DESC"
    )
    .bind(decade_id)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let ctx = YearContext {
        title: format!("{} — Συγκομιδή", decade.label),
        decades: vec![DecadeYears {
            decade_label: decade.label,
            years: years.into_iter().map(|y| y.year).collect(),
        }],
        current_page: "gallery".into(),
        user: None,
    };

    let rendered = state.templates.render("gallery/years.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn photos_by_year(
    State(state): State<AppState>,
    Path((decade_id, year)): Path<(Uuid, i32)>,
) -> Html<String> {
    let decade = sqlx::query_as::<_, crate::models::Decade>(
        "SELECT * FROM decades WHERE id = $1"
    )
    .bind(decade_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let decade = match decade {
        Some(d) => d,
        None => {
            let ctx = serde_json::json!({"title": "Δεν βρέθηκε — Συγκομιδή", "current_page": "gallery", "user": None::<()>});
            let rendered = state.templates.render("error.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    let photos = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT p.* FROM photos p
         JOIN albums a ON p.album_id = a.id
         WHERE a.decade_id = $1 AND EXTRACT(YEAR FROM p.uploaded_at)::int = $2
         ORDER BY p.order_num ASC, p.uploaded_at DESC"
    )
    .bind(decade_id)
    .bind(year)
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let photo_items: Vec<PhotoItem> = photos.iter().map(|p| PhotoItem {
        id: p.id,
        image_url: p.image_url.clone(),
        thumbnail_url: p.thumbnail_url.clone(),
        caption: p.caption.clone(),
        description: p.description.clone(),
        raw_url: p.raw_url.clone(),
    }).collect();

    let ctx = YearPhotosContext {
        title: format!("{} — {} — Συγκομιδή", decade.label, year),
        year,
        decade_label: decade.label,
        photos: photo_items,
        current_page: "gallery".into(),
        user: None,
    };

    let rendered = state.templates.render("gallery/photos_by_year.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

async fn photo_detail(State(state): State<AppState>, Path(photo_id): Path<Uuid>) -> Html<String> {
    let photo = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT * FROM photos WHERE id = $1"
    )
    .bind(photo_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None);

    let photo = match photo {
        Some(p) => p,
        None => {
            let ctx = serde_json::json!({"title": "Δεν βρέθηκε — Συγκομιδή", "current_page": "gallery", "user": None::<()>});
            let rendered = state.templates.render("error.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
            return Html(rendered);
        }
    };

    let album = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums WHERE id = $1"
    )
    .bind(photo.album_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None)
    .unwrap();

    let ctx = PhotoDetailContext {
        title: "Φωτογραφία — Συγκομιδή".into(),
        photo: PhotoItem {
            id: photo.id,
            image_url: photo.image_url,
            thumbnail_url: photo.thumbnail_url,
            caption: photo.caption,
            description: photo.description,
            raw_url: photo.raw_url,
        },
        album_title: album.title,
        album_id: album.id,
        current_page: "gallery".into(),
        user: None,
    };

    let rendered = state.templates.render("gallery/photo_detail.html", &tera::Context::from_serialize(&ctx).unwrap()).unwrap();
    Html(rendered)
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/gallery", get(gallery_redirect))
        .route("/gallery/photographs", get(photographs_gallery))
        .route("/gallery/images", get(images_gallery))
        .route("/gallery/{album_id}", get(album_detail))
        .route("/gallery/decade/{decade_id}", get(decade_years))
        .route("/gallery/decade/{decade_id}/year/{year}", get(photos_by_year))
        .route("/gallery/photo/{photo_id}", get(photo_detail))
}
