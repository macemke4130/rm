// A bike's parts: what's on it now, and what came off (newest first), for its page.
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct BikePart {
    pub id: i32,
    pub part_id: i32,
    pub name: String,
    pub brand: Option<String>,
    pub type_id: Option<i32>,
    pub type_name: Option<String>,
    pub condition: String, // as it was put in the inventory
    pub owner: String,
    pub position: Option<String>, // "front" / "rear" for positioned types
    pub ticket_id: Option<i32>,
    pub installed_by: String,
    pub installed_at: DateTime<Utc>,
    pub installed_distance_m: i32,
    pub removed_at: Option<DateTime<Utc>>,
    pub removed_distance_m: Option<i32>,
    pub removed_to: Option<String>,
}

/// Current parts first (by type), then removed ones, newest first.
pub async fn list(pool: &MySqlPool, bike_id: i32) -> sqlx::Result<Vec<BikePart>> {
    let sql = "SELECT b.id, b.part_id, i.name, i.brand, i.type_id, t.name AS type_name,
        CAST(p.part_condition AS CHAR) AS `condition`, CAST(p.owner AS CHAR) AS owner, CAST(b.position AS CHAR) AS position, b.ticket_id,
        CAST(b.installed_by AS CHAR) AS installed_by, b.installed_at, b.installed_distance_m,
        b.removed_at, b.removed_distance_m, CAST(b.removed_to AS CHAR) AS removed_to
        FROM bike_parts b JOIN parts p ON p.id = b.part_id JOIN items i ON i.id = p.item_id
        LEFT JOIN part_types t ON t.id = i.type_id
        WHERE b.bike_id = ? ORDER BY b.removed_at IS NOT NULL, t.name, b.position, b.removed_at DESC, b.id DESC";
    sqlx::query_as(sql).bind(bike_id).fetch_all(pool).await
}

/// Which bike a part is on (for taking it off). None if not found or already removed.
pub async fn current_bike(pool: &MySqlPool, bike_part_id: i32) -> sqlx::Result<Option<i32>> {
    let sql = "SELECT bike_id FROM bike_parts WHERE id = ? AND removed_at IS NULL";
    sqlx::query_scalar(sql).bind(bike_part_id).fetch_optional(pool).await
}
