// Maps URLs to handler functions. Each handler lives in its own file.
mod health;
mod login;
mod me;
mod shopping;

use crate::state::AppState;
use axum::{routing::get, routing::post, Router};
use tower_http::services::ServeDir;

pub fn router(state: AppState, web_dir: &str) -> Router {
    Router::new()
        .route("/health", get(health::check))
        .route("/health/db", get(health::check_db))
        .route("/api/login", post(login::login))
        .route("/api/me", get(me::me))
        .route("/api/shopping", get(shopping::list).post(shopping::add))
        .route("/api/shopping/got", post(shopping::got))
        // Any other URL is a file from the web interface (e.g. / or /login).
        .fallback_service(ServeDir::new(web_dir))
        .with_state(state)
}
