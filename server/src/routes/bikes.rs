// Bike endpoints: list, add, edit (including retiring), delete. All require a login.
use crate::bikes::{bike_input::BikeInput, queries, Bike};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

// GET /api/bikes  ->  every bike, retired ones last (the page hides those)
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<Bike>>, AppError> {
    Ok(Json(queries::list(&state.pool).await?))
}

// POST /api/bikes  { "owner": "Risa", "brand": "Surly", "model": "Cross-Check", "year": 2019, ... }
pub async fn add(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(input): Json<BikeInput>,
) -> Result<Json<Bike>, AppError> {
    let bike = input.clean().map_err(AppError::BadRequest)?;
    let id = queries::insert(&state.pool, &bike).await?;
    found(queries::find(&state.pool, id).await?)
}

// PUT /api/bikes/{id}  { ...same fields..., "retired": true }
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(input): Json<BikeInput>,
) -> Result<Json<Bike>, AppError> {
    let bike = input.clean().map_err(AppError::BadRequest)?;
    queries::find(&state.pool, id).await?.ok_or(AppError::NotFound("Bike not found"))?;
    queries::update(&state.pool, id, &bike).await?;
    found(queries::find(&state.pool, id).await?)
}

// DELETE /api/bikes/{id}  (only a bike with no work; otherwise retire it)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    queries::find(&state.pool, id).await?.ok_or(AppError::NotFound("Bike not found"))?;
    match queries::delete_unused(&state.pool, id).await? {
        0 => Err(AppError::BadRequest("This bike has work history: retire it instead")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}

fn found(bike: Option<Bike>) -> Result<Json<Bike>, AppError> {
    bike.map(Json).ok_or(AppError::NotFound("Bike not found"))
}
