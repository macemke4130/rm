// A bike's distance: linking it to a Strava bike, and setting its starting total.
// Distance = start_distance_m + rides after start_distance_at (see the SELECT in queries.rs),
// so rides from before the starting total was copied are never counted twice.
use crate::error::AppError;
use serde::Deserialize;
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct DistanceInput {
    pub strava_bike_id: Option<i64>,
    /// None leaves the starting total as it is.
    pub start_distance_m: Option<i32>,
}

pub async fn save(pool: &MySqlPool, bike_id: i32, input: &DistanceInput) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let link = sqlx::query("UPDATE bikes SET strava_bike_id = ? WHERE id = ?")
        .bind(input.strava_bike_id).bind(bike_id).execute(&mut *tx).await;
    if let Err(error) = link {
        // strava_bike_id is unique: one Strava bike can't belong to two of ours.
        return Err(match error.as_database_error().is_some_and(|e| e.is_unique_violation()) {
            true => AppError::BadRequest("That Strava bike is already linked to another bike"),
            false => error.into(),
        });
    }
    if let Some(meters) = input.start_distance_m {
        if !(0..=2_000_000_000).contains(&meters) {
            return Err(AppError::BadRequest("That distance looks wrong"));
        }
        let sql = "UPDATE bikes SET start_distance_m = ?, start_distance_at = UTC_TIMESTAMP() WHERE id = ?";
        sqlx::query(sql).bind(meters).bind(bike_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(())
}
