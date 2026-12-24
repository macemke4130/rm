// An item's copies that are on bikes now, for the item page's "On bikes" table.
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct Installed {
    pub bike_part_id: i32,
    pub bike_id: i32,
    /// "Risa's Surly Cross-Check" (CAST keeps CONCAT's result text, not bytes)
    pub bike: String,
    pub position: Option<String>,
    pub condition: String, // the stock row it came from
    pub owner: String,
    pub installed_by: String,
    pub installed_at: DateTime<Utc>,
    pub ticket_id: Option<i32>,
}

pub async fn for_item(pool: &MySqlPool, item_id: i32) -> sqlx::Result<Vec<Installed>> {
    let sql = "SELECT b.id AS bike_part_id, k.id AS bike_id,
            CAST(CONCAT(k.owner, '''s ', COALESCE(k.nickname, CONCAT(k.brand, ' ', k.model))) AS CHAR) AS bike,
            CAST(b.position AS CHAR) AS position, CAST(p.part_condition AS CHAR) AS `condition`,
            CAST(p.owner AS CHAR) AS owner, CAST(b.installed_by AS CHAR) AS installed_by, b.installed_at, b.ticket_id
        FROM bike_parts b JOIN parts p ON p.id = b.part_id JOIN bikes k ON k.id = b.bike_id
        WHERE p.item_id = ? AND b.removed_at IS NULL ORDER BY bike, b.position";
    sqlx::query_as(sql).bind(item_id).fetch_all(pool).await
}
