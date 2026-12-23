// Changing a ticket's status: open, in progress, done (with who did it), or reopened.
use super::bike_tickets::found;
use crate::bikes::status::{self, Status};
use crate::bikes::ticket::Ticket;
use crate::bikes::{is_person, queries as bikes, ticket_queries as tickets};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct StatusBody {
    status: Status,
    done_by: Option<String>, // when finishing: who did the work (default: whoever is logged in)
    #[serde(default = "crate::bikes::yes")]
    notify: bool, // when finishing: alert the other person ("Send notification of finished bike")
}

// POST /api/bike-tickets/{id}/status  { "status": "done", "done_by": "Risa" }
pub async fn set_status(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>, Json(body): Json<StatusBody>) -> Result<Json<Ticket>, AppError> {
    let done_by = body.done_by.unwrap_or(user.name.clone());
    if !is_person(&done_by) {
        return Err(AppError::BadRequest("done_by must be Mace or Risa"));
    }
    if status::set(&state.pool, id, body.status, &done_by).await? == 0 {
        return Err(AppError::NotFound("Ticket not found, or already done"));
    }
    let ticket = found(tickets::find(&state.pool, id).await?)?;
    if body.status == Status::Done && body.notify {
        let bike = bikes::find(&state.pool, ticket.bike_id).await?.map(|bike| bike.label()).unwrap_or_default();
        let message = if done_by == user.name {
            format!("{} finished work on {bike}", user.name)
        } else {
            format!("{} marked work on {bike} as done by you", user.name) // only the other person sees it
        };
        events::record(&state.pool, user.id, message).await;
    }
    Ok(ticket)
}
