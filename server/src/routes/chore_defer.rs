// POST /api/chores/{id}/defer  ->  { "next_due": "2027-01-16T06:00:00Z" }
// Skips this occurrence of a repeating chore: no points, and it moves to its next due date.
// No alert (nothing was done).
use crate::chores::defer::{defer, Deferred};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde_json::{json, Value};

pub async fn post(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Value>, AppError> {
    match defer(&state.pool, id, state.timezone).await? {
        Deferred::To(next_due) => Ok(Json(json!({ "next_due": next_due }))),
        Deferred::NotFound => Err(AppError::NotFound("Chore not found, or already finished")),
        Deferred::OneTime => Err(AppError::BadRequest("A one-time chore has no next date to defer to")),
    }
}
