// Importing rides from pasted Strava data, listing Strava bikes not linked yet, and each
// person's distance over the last year (for the heads up display).
use crate::rides::parse::{self, Pages};
use crate::rides::{queries, UnlinkedBike};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::State, Json};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub struct ImportResult {
    imported: usize,
    already_had: usize,
    without_bike: usize,
    new_distance_m: i64,
    pages: Option<Pages>,
    unlinked: Vec<UnlinkedBike>,
}

// POST /api/rides/import  (the JSON copied from Strava's training_activities request)
pub async fn import(State(state): State<AppState>, user: AuthUser, Json(paste): Json<Value>) -> Result<Json<ImportResult>, AppError> {
    let parsed = parse::parse(&paste).map_err(AppError::BadRequest)?;
    let total = parsed.rides.len();
    let added = queries::insert_new(&state.pool, parsed.rides, &user.name).await?;
    Ok(Json(ImportResult {
        imported: added.len(),
        already_had: total - added.len(),
        without_bike: parsed.without_bike,
        new_distance_m: added.iter().map(|ride| ride.distance_m as i64).sum(),
        pages: parsed.pages,
        unlinked: queries::unlinked(&state.pool).await?,
    }))
}

// GET /api/rides/unlinked
pub async fn unlinked(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<UnlinkedBike>>, AppError> {
    Ok(Json(queries::unlinked(&state.pool).await?))
}

/// GET /api/rides/last-year: [{name, distance_m}] for Mace and Risa, by bike owner.
pub async fn last_year(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Value>, AppError> {
    let totals = queries::last_year_by_owner(&state.pool).await?;
    Ok(Json(totals.into_iter().map(|(name, distance_m)| serde_json::json!({ "name": name, "distance_m": distance_m })).collect()))
}
