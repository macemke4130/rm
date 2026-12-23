// A bike's distance: link it to a Strava bike and set its starting total; list its rides.
use crate::bikes::distance::{self, DistanceInput};
use crate::bikes::{queries as bikes, Bike};
use crate::rides::{queries as rides, Ride};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};

// PUT /api/bikes/{id}/distance  { "strava_bike_id": 19017264, "start_distance_m": 2414016 }
pub async fn save(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(input): Json<DistanceInput>,
) -> Result<Json<Bike>, AppError> {
    bikes::find(&state.pool, id).await?.ok_or(AppError::NotFound("Bike not found"))?;
    distance::save(&state.pool, id, &input).await?;
    let bike = bikes::find(&state.pool, id).await?;
    bike.map(Json).ok_or(AppError::NotFound("Bike not found"))
}

// GET /api/bikes/{id}/rides  ->  its 30 most recent imported rides
pub async fn rides(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Vec<Ride>>, AppError> {
    Ok(Json(rides::for_bike(&state.pool, id).await?))
}
