// A bike's parts: list (current and past), install one straight from the inventory, take
// one off. Installing a communal part alerts the other person.
use crate::bikes::{queries as bikes, Bike};
use crate::parts::install::{self, Install};
use crate::parts::on_bike::{self, BikePart};
use crate::parts::{alert, position, remove::{take_off, Fate}};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

async fn bike(state: &AppState, id: i32) -> Result<Bike, AppError> {
    bikes::find(&state.pool, id).await?.ok_or(AppError::NotFound("Bike not found"))
}

// GET /api/bikes/{id}/parts
pub async fn list(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Vec<BikePart>>, AppError> {
    Ok(Json(on_bike::list(&state.pool, id).await?))
}

#[derive(Deserialize)]
pub struct InstallBody {
    part_id: i32,
    /// "front" or "rear", for parts of a positioned type.
    position: Option<String>,
    /// What happened to the part it replaces: [{bike_part_id, to: "discarded" | "good" | ...}]
    #[serde(default)]
    replaced: Vec<Fate>,
}

// POST /api/bikes/{id}/parts  { "part_id": 7, "position": "front", "replaced": [...] }  ->  the bike's parts
pub async fn add(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>, Json(body): Json<InstallBody>) -> Result<Json<Vec<BikePart>>, AppError> {
    let bike = bike(&state, id).await?;
    let at = Install { bike_id: id, by: &user.name, distance_m: bike.distance_m, fates: &body.replaced };
    let position = position::check(&state.pool, body.part_id, body.position.as_deref()).await?.map_err(AppError::BadRequest)?;
    if !install::from_stock(&state.pool, body.part_id, position.as_deref(), &at).await? {
        return Err(AppError::BadRequest("None of that part are free in the inventory"));
    }
    alert::communal_used(&state.pool, &user, &[body.part_id], &bike.label()).await?;
    Ok(Json(on_bike::list(&state.pool, id).await?))
}

#[derive(Deserialize)]
pub struct RemoveBody {
    to: String, // "discarded" or the condition it goes back into the inventory in
}

// POST /api/bike-parts/{id}/remove  { "to": "fair" }  ->  the bike's parts
pub async fn remove(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(body): Json<RemoveBody>) -> Result<Json<Vec<BikePart>>, AppError> {
    let bike_id = on_bike::current_bike(&state.pool, id).await?.ok_or(AppError::NotFound("Part not on a bike"))?;
    let distance = bike(&state, bike_id).await?.distance_m;
    let mut conn = state.pool.acquire().await?;
    take_off(&mut conn, id, Some(&body.to), distance).await?;
    Ok(Json(on_bike::list(&state.pool, bike_id).await?))
}
