// Database queries for the bikes table.
use super::{bike_input::BikeInput, Bike};
use sqlx::MySqlPool;

// distance_m adds the rides that started after the starting total was set (bikes/distance.rs).
const SELECT_BIKE: &str = "SELECT id, CAST(owner AS CHAR) AS owner, brand, model, year,
    serial_number, nickname, color, retired, strava_bike_id, start_distance_m,
    CAST(start_distance_m + COALESCE((SELECT SUM(r.distance_m) FROM bike_rides r
        WHERE r.strava_bike_id = bikes.strava_bike_id
        AND (bikes.start_distance_at IS NULL OR r.started_at > bikes.start_distance_at)), 0) AS SIGNED) AS distance_m
    FROM bikes";

/// Every bike: active ones first, then by owner and name.
pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<Bike>> {
    sqlx::query_as(&format!("{SELECT_BIKE} ORDER BY retired, owner, brand, model")).fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<Bike>> {
    sqlx::query_as(&format!("{SELECT_BIKE} WHERE id = ?")).bind(id).fetch_optional(pool).await
}

/// Adds a bike and returns its id.
pub async fn insert(pool: &MySqlPool, bike: &BikeInput) -> sqlx::Result<i32> {
    let sql = "INSERT INTO bikes (owner, brand, model, year, serial_number, nickname, color, retired)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
    let result = bind_fields(sqlx::query(sql), bike).execute(pool).await?;
    Ok(result.last_insert_id() as i32)
}

pub async fn update(pool: &MySqlPool, id: i32, bike: &BikeInput) -> sqlx::Result<()> {
    let sql = "UPDATE bikes SET owner = ?, brand = ?, model = ?, year = ?, serial_number = ?,
        nickname = ?, color = ?, retired = ? WHERE id = ?";
    bind_fields(sqlx::query(sql), bike).bind(id).execute(pool).await?;
    Ok(())
}

// Adding and editing set the same columns, in the same order.
type Query<'q> = sqlx::query::Query<'q, sqlx::MySql, sqlx::mysql::MySqlArguments>;
fn bind_fields<'q>(query: Query<'q>, bike: &'q BikeInput) -> Query<'q> {
    query.bind(&bike.owner).bind(&bike.brand).bind(&bike.model).bind(bike.year)
        .bind(&bike.serial_number).bind(&bike.nickname).bind(&bike.color).bind(bike.retired)
}

/// Deletes a bike that has no tickets (one added by mistake). Returns rows deleted.
pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM bikes WHERE id = ? AND NOT EXISTS (SELECT 1 FROM bike_tickets WHERE bike_id = ?)
        AND NOT EXISTS (SELECT 1 FROM bike_parts WHERE bike_id = ?)";
    Ok(sqlx::query(sql).bind(id).bind(id).bind(id).execute(pool).await?.rows_affected())
}
