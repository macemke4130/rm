// Database queries for imported rides.
use super::{Ride, UnlinkedBike};
use sqlx::MySqlPool;

/// Stores rides, skipping ones already imported. Returns the new rides.
pub async fn insert_new(pool: &MySqlPool, rides: Vec<Ride>, imported_by: &str) -> sqlx::Result<Vec<Ride>> {
    let mut tx = pool.begin().await?;
    let mut added = Vec::new();
    for ride in rides {
        // INSERT IGNORE skips a ride whose strava_id is already stored.
        let sql = "INSERT IGNORE INTO bike_rides (strava_id, strava_bike_id, name, sport_type, distance_m, started_at, imported_by)
            VALUES (?, ?, ?, ?, ?, ?, ?)";
        let result = sqlx::query(sql).bind(ride.strava_id).bind(ride.strava_bike_id).bind(&ride.name)
            .bind(&ride.sport_type).bind(ride.distance_m).bind(ride.started_at).bind(imported_by)
            .execute(&mut *tx).await?;
        if result.rows_affected() == 1 {
            added.push(ride);
        }
    }
    tx.commit().await?;
    Ok(added)
}

/// Strava bikes with rides that aren't linked to any of our bikes, newest ride first.
pub async fn unlinked(pool: &MySqlPool) -> sqlx::Result<Vec<UnlinkedBike>> {
    let sql = "SELECT r.strava_bike_id, COUNT(*) AS rides, CAST(SUM(r.distance_m) AS SIGNED) AS distance_m,
            (SELECT x.name FROM bike_rides x WHERE x.strava_bike_id = r.strava_bike_id ORDER BY x.started_at DESC LIMIT 1) AS last_ride_name,
            MAX(r.started_at) AS last_ride_at, MAX(CAST(r.imported_by AS CHAR)) AS imported_by
        FROM bike_rides r LEFT JOIN bikes b ON b.strava_bike_id = r.strava_bike_id
        WHERE b.id IS NULL GROUP BY r.strava_bike_id ORDER BY last_ride_at DESC";
    sqlx::query_as(sql).fetch_all(pool).await
}

/// One bike's most recent rides.
pub async fn for_bike(pool: &MySqlPool, bike_id: i32) -> sqlx::Result<Vec<Ride>> {
    let sql = "SELECT r.strava_id, r.strava_bike_id, r.name, r.sport_type, r.distance_m, r.started_at
        FROM bike_rides r JOIN bikes b ON b.strava_bike_id = r.strava_bike_id
        WHERE b.id = ? ORDER BY r.started_at DESC LIMIT 30";
    sqlx::query_as(sql).bind(bike_id).fetch_all(pool).await
}

/// Distance each person rode in the last 365 days, by who owns the bike (Mace, then Risa).
/// Only rides on bikes linked to one of ours count; a person with no rides gets 0.
pub async fn last_year_by_owner(pool: &MySqlPool) -> sqlx::Result<Vec<(String, i64)>> {
    let sql = "SELECT p.name, CAST(COALESCE(SUM(r.distance_m), 0) AS SIGNED)
        FROM (SELECT 'Mace' AS name UNION ALL SELECT 'Risa') p
        LEFT JOIN bikes b ON CAST(b.owner AS CHAR) = p.name
        LEFT JOIN bike_rides r ON r.strava_bike_id = b.strava_bike_id AND r.started_at >= NOW() - INTERVAL 365 DAY
        GROUP BY p.name ORDER BY p.name";
    sqlx::query_as(sql).fetch_all(pool).await
}
