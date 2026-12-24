// PUT /api/bike-labor/{id}/note  { "note": "Rear" }  ->  the item's ticket
// Sets or clears (null or "") one labor item's note. Never sends an alert.
use super::bike_tickets::found;
use crate::bikes::ticket::Ticket;
use crate::bikes::{labor_note, ticket_queries as tickets};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct NoteBody {
    note: Option<String>,
}

pub async fn set(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(body): Json<NoteBody>) -> Result<Json<Ticket>, AppError> {
    let note = labor_note::clean(body.note).map_err(AppError::BadRequest)?;
    let ticket_id = labor_note::set(&state.pool, id, note.as_deref()).await?.ok_or(AppError::NotFound("Item not found, or its ticket is done"))?;
    found(tickets::find(&state.pool, ticket_id).await?)
}
