// Repair ticket endpoints: queue, a bike's history, one ticket, create, edit, delete.
use crate::bikes::ticket::{Ticket, TicketInput};
use crate::bikes::ticket_queries::{self as queries, Which};
use crate::bikes::{queries as bikes, Bike};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use sqlx::MySqlPool;

// GET /api/bike-tickets  ->  the repair queue (unfinished work)
pub async fn queue(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<Ticket>>, AppError> {
    Ok(Json(queries::list(&state.pool, Which::Queue).await?))
}

// GET /api/bikes/{id}/tickets  ->  one bike's work, newest first
pub async fn history(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Vec<Ticket>>, AppError> {
    Ok(Json(queries::list(&state.pool, Which::Bike(id)).await?))
}

// GET /api/bike-tickets/{id}
pub async fn one(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Ticket>, AppError> {
    found(queries::find(&state.pool, id).await?)
}

// POST /api/bike-tickets  { "bike_id": 3, "notes": "<p>...</p>", "needed_by": null, "labor": [{ "name": "Lube chain" }] }
pub async fn create(State(state): State<AppState>, user: AuthUser, Json(input): Json<TicketInput>) -> Result<Json<Ticket>, AppError> {
    let input = input.clean().map_err(AppError::BadRequest)?;
    let bike = active_bike(&state.pool, input.bike_id).await?;
    if input.labor.is_empty() && input.notes.is_none() {
        return Err(AppError::BadRequest("Add some labor or notes"));
    }
    let id = queries::create(&state.pool, &input, &user.name).await?;
    if input.notify {
        let names: Vec<String> = input.labor.iter().map(|item| item.name.clone()).collect();
        let tasks = if names.is_empty() { String::new() } else { format!(": {}", events::list_names(&names)) };
        events::record(&state.pool, user.id, format!("{} requested work on {}{tasks}", user.name, bike.label())).await;
    }
    found(queries::find(&state.pool, id).await?)
}

// PUT /api/bike-tickets/{id}  { "bike_id": 3, "notes": "...", "needed_by": "2027-01-10" }
pub async fn update(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<TicketInput>) -> Result<Json<Ticket>, AppError> {
    let input = input.clean().map_err(AppError::BadRequest)?;
    active_bike(&state.pool, input.bike_id).await?;
    if queries::update(&state.pool, id, &input).await? == 0 {
        return Err(AppError::NotFound("Ticket not found, or already done"));
    }
    found(queries::find(&state.pool, id).await?)
}

// DELETE /api/bike-tickets/{id}  (unfinished tickets only)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match crate::bikes::ticket_delete::delete_unfinished(&state.pool, id).await? {
        0 => Err(AppError::NotFound("Ticket not found, or already done")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}

async fn active_bike(pool: &MySqlPool, id: i32) -> Result<Bike, AppError> {
    let bike = bikes::find(pool, id).await?.ok_or(AppError::BadRequest("Pick a bike"))?;
    if bike.retired { Err(AppError::BadRequest("That bike is retired")) } else { Ok(bike) }
}

pub fn found(ticket: Option<Ticket>) -> Result<Json<Ticket>, AppError> {
    ticket.map(Json).ok_or(AppError::NotFound("Ticket not found"))
}
