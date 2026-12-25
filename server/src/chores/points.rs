// Points: each person's banked points (from finished chores a cleanup has deleted,
// storage/chores.rs) plus the points of their finished chores still in the table.
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct PointsTotal {
    pub name: String,
    pub points: i64,
}

pub async fn totals(pool: &MySqlPool) -> sqlx::Result<Vec<PointsTotal>> {
    // SUM gives a DECIMAL in MySQL; CAST makes it a whole number Rust reads as i64.
    sqlx::query_as(
        "SELECT CAST(u.display_name AS CHAR) AS name,
            CAST(u.banked_points + COALESCE((SELECT SUM(c.points) FROM chores c WHERE c.done_by = u.display_name), 0) AS SIGNED) AS points
         FROM users u WHERE u.display_name IS NOT NULL ORDER BY name",
    )
    .fetch_all(pool)
    .await
}
