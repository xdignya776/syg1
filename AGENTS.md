# Sygkomidh Rust — Agent Guide

## Tech Stack
- **Axum 0.8** — Web framework
- **Tera 1.x** — Template engine
- **SQLx 0.8** — PostgreSQL driver (non-macro API, no compile-time DB needed)
- **tower-sessions 0.14** — Session management (MemoryStore)
- **Tailwind CSS** (via CDN) — Styling
- **HTMX 2.x** — Interactivity
- **Argon2** — Password hashing

## Build & Run
```bash
# Set up PostgreSQL, then:
# Create database: createdb sygkomidh
# Copy .env.example to .env, edit DATABASE_URL
cargo run
```

## Project Rules
- Use `sqlx::query_as::<_, ModelType>("SQL")` — NOT the `query_as!` macro (prevents offline build issues)
- All templates live in `src/templates/` with Tera syntax
- Templates extend `base.html` and fill `{% block content %}`
- Routes use Axum method chaining: `.route("/path", get(handler).post(handler))`
- Use `sqlx::query_scalar("...").bind(val)` for single-value queries
- Use `sqlx::query_as::<_, ModelType>("...").bind(val)` for row queries
- Session extractor: `session: Session` parameter in handler
- All handler params: `State(state): State<AppState>` first, then `session: Session`, then `Path/Query/Form`
