// POST /api/lead-alerts/{event_id}  { "message": "Catch me if you can" }  (or null)
// The new chore points leader sends their held "You just lost the lead" alert, with their
// message added after the fixed text. Sending null sends the fixed text alone.
use crate::{auth::AuthUser, error::AppError, lead::alert, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Body {
    message: Option<String>,
}

pub async fn send(State(state): State<AppState>, user: AuthUser, Path(event_id): Path<i32>, Json(body): Json<Body>) -> Result<StatusCode, AppError> {
    let message = body.message.as_deref().map(str::trim).filter(|text| !text.is_empty());
    if message.is_some_and(|text| text.chars().count() > 200) {
        return Err(AppError::BadRequest("The message must be 200 characters or fewer"));
    }
    match alert::release(&state.pool, user.id, event_id, message).await? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(AppError::BadRequest("Too late: it was already sent without a message")),
    }
}
