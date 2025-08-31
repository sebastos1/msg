use axum::{
    Router,
    routing::{get, post},
};
use sqlx::sqlite::SqlitePool;
use tower_http::cors::CorsLayer;

mod db;
mod handlers;
mod models;

use handlers::*;

#[derive(Clone)]
pub struct AppState {
    db: SqlitePool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = "sqlite:messenger.db";

    if !std::path::Path::new("messenger.db").exists() {
        std::fs::File::create("messenger.db")?;
    }

    let pool = SqlitePool::connect(database_url).await?;

    db::setup_database(&pool).await?;

    let state = AppState { db: pool };

    let app = Router::new()
        .route("/register", post(register_user))
        .route("/login", post(login_user))
        .route("/users/{username}/keys", get(get_user_keys))
        .route("/health", get(|| async { "OK" }))
        .layer(CorsLayer::permissive())
        .with_state(state);

    println!("Server running on http://localhost:3033");

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3033").await?;
    axum::serve(listener, app).await?;

    Ok(())
}
