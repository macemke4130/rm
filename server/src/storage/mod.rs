// How much of the database's space is used (JawsDB's free plan allows 5 MB), for the
// Settings page's storage meter. Cleanups that free space are in cleanup.rs.
pub mod chores;
pub mod cleanup;

use serde::Serialize;
use sqlx::MySqlPool;

/// JawsDB's free plan limit.
pub const LIMIT_BYTES: i64 = 5 * 1024 * 1024;

/// The retired folks app's tables: kept for when it's rebuilt, so left out of the
/// table list, though their space still counts towards the limit.
pub const FOLKS_TABLES: [&str; 4] = ["folks", "hangs", "folks_at_hangs", "facts"];

#[derive(Serialize, sqlx::FromRow)]
pub struct TableSize {
    pub name: String,
    /// MySQL's estimate, not an exact count (exact counts would read every row).
    pub rows: i64,
    /// Data plus indexes. Every table and index takes at least 16 KB, even when empty.
    pub bytes: i64,
}

/// Every table's size, biggest first, read from MySQL's own statistics (no data is read).
pub async fn tables(pool: &MySqlPool) -> sqlx::Result<Vec<TableSize>> {
    let mut conn = pool.acquire().await?;
    // MySQL caches these statistics for up to a day; ask for fresh ones, so a cleanup
    // shows up in the meter straight away. This only affects this one connection.
    sqlx::query("SET SESSION information_schema_stats_expiry = 0").execute(&mut *conn).await?;
    sqlx::query_as(
        "SELECT CAST(TABLE_NAME AS CHAR) AS name, CAST(COALESCE(TABLE_ROWS, 0) AS SIGNED) AS `rows`,
            CAST(DATA_LENGTH + INDEX_LENGTH AS SIGNED) AS bytes
         FROM information_schema.TABLES WHERE TABLE_SCHEMA = DATABASE() ORDER BY bytes DESC",
    )
    .fetch_all(&mut *conn)
    .await
}
