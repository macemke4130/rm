// Maps URLs to handler functions. Each handler lives in its own file.
mod chore_actions;
mod chores;
mod events;
mod health;
mod locations;
mod login;
mod me;
mod shopping;

use crate::{config::Config, cors, state::AppState};
use axum::{routing::delete, routing::get, routing::post, Router};
use tower_http::services::ServeDir;

pub fn router(state: AppState, config: &Config) -> Router {
    Router::new()
        .route("/health", get(health::check))
        .route("/health/db", get(health::check_db))
        .route("/api/login", post(login::login))
        .route("/api/me", get(me::me))
        .route("/api/shopping", get(shopping::list).post(shopping::add))
        .route("/api/shopping/got", post(shopping::got))
        .route("/api/chores", get(chores::list).post(chores::add))
        .route("/api/chores/points", get(chore_actions::totals))
        .route("/api/chores/{id}", delete(chores::delete).put(chore_actions::update))
        .route("/api/chores/{id}/done", post(chore_actions::done))
        .route("/api/events", get(events::list))
        .route("/api/location", post(locations::report))
        .route("/api/locations", get(locations::latest))
        // Any other URL is a file from the web interface (e.g. / or /login).
        .fallback_service(ServeDir::new(&config.web_dir))
        .layer(cors::layer(&config.allowed_origins))
        .with_state(state)
}
