// Chore list endpoints: list, add, delete. All require a login.
use crate::chores::{new_chore::NewChore, queries, Chore};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use chrono::Utc;

// GET /api/chores  ->  unfinished chores, soonest first
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<Chore>>, AppError> {
    Ok(Json(queries::unfinished(&state.pool, state.timezone).await?))
}

// POST /api/chores  { "chore_name": "Trash", "points": 15, "kind": "weekly", "weekday": 3 }
pub async fn add(
    State(state): State<AppState>,
    user: AuthUser,
    Json(new): Json<NewChore>,
) -> Result<Json<Chore>, AppError> {
    new.validate().map_err(AppError::BadRequest)?;
    let (repeat, due) = new.schedule(state.timezone, Utc::now());
    // queries::insert takes a Chore; the id and dates are filled in by the database.
    let chore = Chore {
        id: 0,
        chore_name: new.chore_name,
        notes: new.notes.filter(|notes| !notes.trim().is_empty()),
        points: new.points,
        repeat,
        date_due: Some(due),
        added_by: user.name.clone(),
        last_done_by: None,
        last_done_at: None,
    };
    let id = queries::insert(&state.pool, &chore, due, &user.name).await?;
    let message = format!("{} added a chore: {}", user.name, chore.chore_name);
    events::record(&state.pool, user.id, message).await;
    Ok(Json(queries::find(&state.pool, id, state.timezone).await?))
}

// DELETE /api/chores/{id}
pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
) -> Result<StatusCode, AppError> {
    match queries::delete_unfinished(&state.pool, id).await? {
        0 => Err(AppError::NotFound("Chore not found, or already finished")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}
