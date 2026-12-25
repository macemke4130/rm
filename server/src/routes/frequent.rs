// The frequent chores menu: list, add, edit, delete. All require a login; changing the
// menu never alerts (doing a chore can: frequent_done.rs).
use crate::frequent::{queries, FrequentChore, FrequentInput};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

const NOT_FOUND: AppError = AppError::NotFound("Frequent chore not found");

// GET /api/frequent-chores  ->  the menu, most used first, with each item's stats
pub async fn list(State(state): State<AppState>, user: AuthUser) -> Result<Json<Vec<FrequentChore>>, AppError> {
    Ok(Json(queries::list(&state.pool, &user.name).await?))
}

// POST /api/frequent-chores  { "name": "Dishes", "points": 5, "notes": null }
pub async fn add(State(state): State<AppState>, user: AuthUser, Json(input): Json<FrequentInput>) -> Result<Json<FrequentChore>, AppError> {
    let input = input.clean().map_err(AppError::BadRequest)?;
    let id = queries::insert(&state.pool, &input, &user.name).await.map_err(taken)?;
    queries::find(&state.pool, id, &user.name).await?.map(Json).ok_or(NOT_FOUND)
}

// PUT /api/frequent-chores/{id}  { ...same fields... }  (new points count from the next tap)
pub async fn update(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>, Json(input): Json<FrequentInput>) -> Result<Json<FrequentChore>, AppError> {
    let input = input.clean().map_err(AppError::BadRequest)?;
    queries::find(&state.pool, id, &user.name).await?.ok_or(NOT_FOUND)?;
    queries::update(&state.pool, id, &input).await.map_err(taken)?;
    queries::find(&state.pool, id, &user.name).await?.map(Json).ok_or(NOT_FOUND)
}

// DELETE /api/frequent-chores/{id}  (points already earned are kept)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match queries::delete(&state.pool, id).await? {
        0 => Err(NOT_FOUND),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}

/// Names are unique, so the menu never has two "Dishes".
fn taken(error: sqlx::Error) -> AppError {
    let unique = error.as_database_error().is_some_and(|e| e.is_unique_violation());
    if unique { AppError::BadRequest("There's already a frequent chore with that name") } else { error.into() }
}
