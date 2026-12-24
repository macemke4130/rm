// Parts on a repair ticket: reserve one from the inventory, or take it back off.
// They're installed on the bike when the ticket is marked Done (bike_ticket_actions.rs).
use super::bike_tickets::found;
use crate::bikes::{ticket::Ticket, ticket_queries as tickets};
use crate::parts::{position, reserve};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct AddBody {
    part_id: i32,
    /// "front" or "rear", for parts of a positioned type (tires, brakes...).
    position: Option<String>,
}

// POST /api/bike-tickets/{id}/parts  { "part_id": 7, "position": "rear" }  ->  the ticket
pub async fn add(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(body): Json<AddBody>) -> Result<Json<Ticket>, AppError> {
    let ticket = found(tickets::find(&state.pool, id).await?)?;
    if ticket.status == "done" {
        return Err(AppError::BadRequest("Reopen the ticket to add parts"));
    }
    let position = position::check(&state.pool, body.part_id, body.position.as_deref()).await?.map_err(AppError::BadRequest)?;
    if !reserve::add(&state.pool, id, body.part_id, position.as_deref()).await? {
        return Err(AppError::BadRequest("None of that part are free in the inventory"));
    }
    found(tickets::find(&state.pool, id).await?)
}

// DELETE /api/ticket-parts/{id}  ->  the ticket (the part goes back into the inventory)
pub async fn remove(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Ticket>, AppError> {
    let ticket_id = reserve::remove(&state.pool, id).await?.ok_or(AppError::NotFound("Part not on a ticket, or already installed"))?;
    found(tickets::find(&state.pool, ticket_id).await?)
}
