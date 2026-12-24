// Changing a ticket's status: any status from the list; Done also records who did it and
// installs the ticket's parts on the bike, and any other status on a done ticket reopens it.
use super::bike_tickets::found;
use crate::bikes::{status, statuses};
use crate::bikes::ticket::Ticket;
use crate::bikes::{is_person, queries as bikes, ticket_queries as tickets};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use crate::parts::{alert, install::{self, Install}, remove::Fate};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct StatusBody {
    status_id: i32,
    done_by: Option<String>, // when finishing: who did the work (default: whoever is logged in)
    #[serde(default = "crate::bikes::yes")]
    notify: bool,
    /// When finishing: what happened to parts the ticket's parts replace (parts/remove.rs).
    #[serde(default)]
    replaced: Vec<Fate>, // when finishing: alert the other person ("Send notification of finished bike")
}

// POST /api/bike-tickets/{id}/status  { "status_id": 3, "done_by": "Risa" }
pub async fn set_status(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>, Json(body): Json<StatusBody>) -> Result<Json<Ticket>, AppError> {
    let done_by = body.done_by.unwrap_or(user.name.clone());
    if !is_person(&done_by) {
        return Err(AppError::BadRequest("done_by must be Mace or Risa"));
    }
    let new_status = statuses::find(&state.pool, body.status_id).await?.ok_or(AppError::BadRequest("Unknown status"))?;
    let finishing = new_status.stage == "done";
    if status::set(&state.pool, id, &new_status, &done_by).await? == 0 {
        return Err(AppError::NotFound("Ticket not found, or already done"));
    }
    if finishing {
        finish(&state, &user, id, &done_by, body.notify, &body.replaced).await?;
    }
    found(tickets::find(&state.pool, id).await?)
}

/// Done: installs the ticket's reserved parts on the bike (alerting if any are communal),
/// then the "finished work" alert unless it was unticked.
async fn finish(state: &AppState, user: &AuthUser, id: i32, done_by: &str, notify: bool, replaced: &[Fate]) -> Result<(), AppError> {
    let ticket = found(tickets::find(&state.pool, id).await?)?;
    let bike = bikes::find(&state.pool, ticket.bike_id).await?.ok_or(AppError::NotFound("Bike not found"))?;
    let at = Install { bike_id: bike.id, by: done_by, distance_m: bike.distance_m, fates: replaced };
    let installed = install::from_ticket(&state.pool, id, &at).await?;
    alert::communal_used(&state.pool, user, &installed, &bike.label()).await?;
    if notify {
        let bike = bike.label();
        let message = if done_by == user.name {
            format!("{} finished work on {bike}", user.name)
        } else {
            format!("{} marked work on {bike} as done by you", user.name) // only the other person sees it
        };
        events::record(&state.pool, user.id, message).await;
    }
    Ok(())
}
