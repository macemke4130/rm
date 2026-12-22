// Maps URLs to handler functions. Each handler lives in its own file.
mod health;
mod login;
mod me;
mod shopping;

use crate::state::AppState;
use axum::{routing::get, routing::post, Router};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::check))
        .route("/health/db", get(health::check_db))
        .route("/api/login", post(login::login))
        .route("/api/me", get(me::me))
        .route("/api/shopping", get(shopping::list).post(shopping::add))
        .route("/api/shopping/got", post(shopping::got))
        .with_state(state)
}
