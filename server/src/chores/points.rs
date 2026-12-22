// Points: everything each person has ever finished, added up.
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
        "SELECT CAST(done_by AS CHAR) AS name, CAST(SUM(points) AS SIGNED) AS points
         FROM chores WHERE done_by IS NOT NULL GROUP BY done_by ORDER BY name",
    )
    .fetch_all(pool)
    .await
}
