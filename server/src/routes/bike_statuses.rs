// Ticket statuses: list, add, rename (or change stage), reorder, delete unused.
// Each change returns the whole list, so the page can redraw it.
use crate::bikes::status_edit::{self, DUPLICATE};
use crate::bikes::statuses::{self, BikeStatus, StatusInput};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

type List = Result<Json<Vec<BikeStatus>>, AppError>;

async fn all(state: &AppState) -> List {
    Ok(Json(statuses::list(&state.pool).await?))
}

/// A taken name is the person's mistake, not a server error.
fn duplicate(error: sqlx::Error) -> AppError {
    match error.as_database_error().is_some_and(|e| e.is_unique_violation()) {
        true => AppError::BadRequest(DUPLICATE),
        false => error.into(),
    }
}

// GET /api/bike-statuses
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> List {
    all(&state).await
}

// POST /api/bike-statuses  { "name": "Waiting for parts", "stage": "in_progress" }
pub async fn add(State(state): State<AppState>, _user: AuthUser, Json(input): Json<StatusInput>) -> List {
    let input = input.clean().map_err(AppError::BadRequest)?;
    status_edit::insert(&state.pool, &input).await.map_err(duplicate)?;
    all(&state).await
}

// PUT /api/bike-statuses/{id}  { "name": "...", "stage": "open" }
pub async fn update(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<StatusInput>) -> List {
    let input = input.clean().map_err(AppError::BadRequest)?;
    statuses::find(&state.pool, id).await?.ok_or(AppError::NotFound("Status not found"))?;
    status_edit::update(&state.pool, id, &input).await.map_err(duplicate)?;
    all(&state).await
}

#[derive(Deserialize)]
pub struct OrderBody {
    ids: Vec<i32>,
}

// POST /api/bike-statuses/order  { "ids": [1, 5, 2] }
pub async fn reorder(State(state): State<AppState>, _user: AuthUser, Json(body): Json<OrderBody>) -> List {
    status_edit::reorder(&state.pool, &body.ids).await?;
    all(&state).await
}

// DELETE /api/bike-statuses/{id}
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> List {
    match status_edit::delete_unused(&state.pool, id).await? {
        0 => Err(AppError::BadRequest("Only an added status that no ticket uses can be deleted")),
        _ => all(&state).await,
    }
}
