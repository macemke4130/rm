// GET /api/settings  ->  { "frequent_alerts": false }   the logged-in person's settings
// PUT /api/settings  { "frequent_alerts": true }        change them
use crate::user_settings::{self, UserSettings};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::State, Json};

pub async fn get(State(state): State<AppState>, user: AuthUser) -> Result<Json<UserSettings>, AppError> {
    Ok(Json(user_settings::get(&state.pool, user.id).await?))
}

pub async fn put(State(state): State<AppState>, user: AuthUser, Json(settings): Json<UserSettings>) -> Result<Json<UserSettings>, AppError> {
    user_settings::set(&state.pool, user.id, &settings).await?;
    Ok(Json(settings))
}
