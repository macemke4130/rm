// Simple endpoints to confirm the server and the database are reachable.
use crate::state::AppState;
use axum::{extract::State, http::StatusCode};

pub async fn check() -> &'static str {
    "ok"
}

pub async fn check_db(State(state): State<AppState>) -> (StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&state.pool).await {
        Ok(_) => (StatusCode::OK, "database ok"),
        Err(error) => {
            // Details go to the server log only, never to the public response.
            eprintln!("database check failed: {error}");
            (StatusCode::SERVICE_UNAVAILABLE, "database unavailable")
        }
    }
}
