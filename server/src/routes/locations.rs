// Location sharing endpoints. Both require a login.
use crate::locations::{queries, LatestLocation, NewLocation};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::State, http::StatusCode, Json};

// POST /api/location  { "latitude": 51.5, "longitude": -0.12, "accuracy_m": 15 }
// Phones call this to report where they are. Returns "204 No Content" on success.
pub async fn report(
    State(state): State<AppState>,
    user: AuthUser,
    Json(location): Json<NewLocation>,
) -> Result<StatusCode, AppError> {
    location.validate().map_err(AppError::BadRequest)?;
    queries::record(&state.pool, user.id, &location).await?;
    Ok(StatusCode::NO_CONTENT)
}

// GET /api/locations  ->  [{ "name": "Risa", "latitude": ..., "recorded_at": ... }, ...]
pub async fn latest(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<Vec<LatestLocation>>, AppError> {
    Ok(Json(queries::latest(&state.pool).await?))
}
