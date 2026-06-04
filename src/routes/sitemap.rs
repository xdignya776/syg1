use axum::{extract::State, response::Html, routing::get, Router};

use crate::routes::AppState;

async fn sitemap_xml(State(state): State<AppState>) -> Html<String> {
    let posts = sqlx::query_as::<_, crate::models::Post>(
        "SELECT * FROM posts ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let albums = sqlx::query_as::<_, crate::models::Album>(
        "SELECT * FROM albums ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let photos = sqlx::query_as::<_, crate::models::Photo>(
        "SELECT * FROM photos ORDER BY uploaded_at DESC"
    )
    .fetch_all(&state.db)
    .await
    .unwrap_or_default();

    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
"#,
    );

    let static_pages = [
        ("https://sygkomidi.com", "1.0", "daily"),
        ("https://sygkomidi.com/about", "0.8", "monthly"),
        ("https://sygkomidi.com/privacy", "0.3", "yearly"),
        ("https://sygkomidi.com/terms", "0.3", "yearly"),
        ("https://sygkomidi.com/blog", "0.9", "weekly"),
        ("https://sygkomidi.com/gallery/photographs", "0.9", "weekly"),
        ("https://sygkomidi.com/gallery/images", "0.8", "weekly"),
        ("https://sygkomidi.com/contact", "0.6", "monthly"),
    ];

    for (loc, priority, changefreq) in &static_pages {
        xml.push_str(&format!(
            "  <url><loc>{}</loc><priority>{}</priority><changefreq>{}</changefreq></url>\n",
            loc, priority, changefreq
        ));
    }

    for post in &posts {
        xml.push_str(&format!(
            "  <url><loc>https://sygkomidi.com/blog/{}</loc><lastmod>{}</lastmod><priority>0.7</priority></url>\n",
            post.id,
            post.created_at.format("%Y-%m-%d")
        ));
    }

    for album in &albums {
        xml.push_str(&format!(
            "  <url><loc>https://sygkomidi.com/gallery/{}</loc><lastmod>{}</lastmod><priority>0.7</priority></url>\n",
            album.id,
            album.created_at.format("%Y-%m-%d")
        ));
    }

    for photo in &photos {
        xml.push_str(&format!(
            "  <url><loc>https://sygkomidi.com/gallery/photo/{}</loc><lastmod>{}</lastmod><priority>0.5</priority></url>\n",
            photo.id,
            photo.uploaded_at.format("%Y-%m-%d")
        ));
    }

    xml.push_str("</urlset>");
    Html(xml)
}

pub fn routes() -> Router<AppState> {
    Router::new().route("/sitemap.xml", get(sitemap_xml))
}
