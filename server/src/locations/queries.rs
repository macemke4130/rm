// Database queries for the locations table.
use super::{LatestLocation, NewLocation};
use sqlx::MySqlPool;

/// Stores a report, then deletes this user's reports older than 24 hours.
/// Only "where are they now" is needed, and JawsDB's free plan is limited to 5 MB.
pub async fn record(pool: &MySqlPool, user_id: i32, location: &NewLocation) -> sqlx::Result<()> {
    sqlx::query(
        "INSERT INTO locations (user_id, latitude, longitude, accuracy_m) VALUES (?, ?, ?, ?)",
    )
    .bind(user_id)
    .bind(location.latitude)
    .bind(location.longitude)
    .bind(location.accuracy_m)
    .execute(pool)
    .await?;

    sqlx::query("DELETE FROM locations WHERE user_id = ? AND recorded_at < NOW() - INTERVAL 1 DAY")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// The newest report for each person.
pub async fn latest(pool: &MySqlPool) -> sqlx::Result<Vec<LatestLocation>> {
    sqlx::query_as(
        "SELECT CAST(users.display_name AS CHAR) AS name,
                locations.latitude, locations.longitude, locations.accuracy_m, locations.recorded_at
         FROM locations JOIN users ON users.id = locations.user_id
         WHERE locations.id IN (SELECT MAX(id) FROM locations GROUP BY user_id)
           AND users.display_name IS NOT NULL
         ORDER BY name",
    )
    .fetch_all(pool)
    .await
}
