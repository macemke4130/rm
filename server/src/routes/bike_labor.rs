// A ticket's labor items: add one, tick it off (or un-tick it), remove it.
use super::bike_tickets::found;
use crate::bikes::ticket::{NewLabor, Ticket};
use crate::bikes::{labor, ticket_queries as tickets};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use serde::Deserialize;

// POST /api/bike-tickets/{id}/labor  { "name": "Install grips", "note": "the blue ones" }
pub async fn add(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(item): Json<NewLabor>) -> Result<Json<Ticket>, AppError> {
    let item = item.clean().map_err(AppError::BadRequest)?;
    let ticket = found(tickets::find(&state.pool, id).await?)?;
    if ticket.status == "done" {
        return Err(AppError::BadRequest("Reopen the ticket to add work"));
    }
    let mut conn = state.pool.acquire().await?;
    labor::add(&mut conn, id, &item).await?;
    found(tickets::find(&state.pool, id).await?)
}

#[derive(Deserialize)]
pub struct TickBody {
    done: bool,
}

// POST /api/bike-labor/{id}  { "done": true }  ->  the item's ticket
pub async fn tick(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>, Json(body): Json<TickBody>) -> Result<Json<Ticket>, AppError> {
    let by = body.done.then_some(user.name.as_str());
    let ticket_id = labor::tick(&state.pool, id, by).await?.ok_or(AppError::NotFound("Item not found, or its ticket is done"))?;
    found(tickets::find(&state.pool, ticket_id).await?)
}

// DELETE /api/bike-labor/{id}
pub async fn remove(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match labor::remove(&state.pool, id).await? {
        0 => Err(AppError::NotFound("Item not found, or its ticket is done")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}
