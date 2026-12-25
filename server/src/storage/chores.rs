// The finished chores cleanup: chores finished more than 30 days ago are deleted, after
// their points are added to each person's users.banked_points, so the totals don't change.
// Newer ones stay, because "Last done…", the frequent chores' counts and Undo read them.
// Banking and deleting happen in one transaction with one cutoff time, so a row is
// either banked and deleted or neither (never counted twice, never lost).
use chrono::{Duration, Utc};
use sqlx::MySqlPool;

/// Finished more than 30 days ago. The old app's undated ones (the zero date, or none)
/// count as old. Used for the count on the Settings page.
pub const OLD_CHORES: &str = "FROM chores WHERE done_by IS NOT NULL AND (date_complete IS NULL OR date_complete < NOW() - INTERVAL 30 DAY)";

const OLD_BEFORE_CUTOFF: &str = "FROM chores WHERE done_by IS NOT NULL AND (date_complete IS NULL OR date_complete < ?)";

/// Banks the points, deletes the rows, then gives the space back. Returns rows deleted.
pub async fn run(pool: &MySqlPool) -> sqlx::Result<u64> {
    let cutoff = Utc::now() - Duration::days(30);
    let mut tx = pool.begin().await?;
    // Lock the rows first, so a chore can't change between adding up and deleting.
    sqlx::query(&format!("SELECT id {OLD_BEFORE_CUTOFF} FOR UPDATE")).bind(cutoff).fetch_all(&mut *tx).await?;
    let sql = format!("SELECT CAST(done_by AS CHAR), CAST(SUM(points) AS SIGNED) {OLD_BEFORE_CUTOFF} GROUP BY done_by");
    let totals: Vec<(String, i64)> = sqlx::query_as(&sql).bind(cutoff).fetch_all(&mut *tx).await?;
    for (name, points) in &totals {
        sqlx::query("UPDATE users SET banked_points = banked_points + ? WHERE display_name = ?")
            .bind(points)
            .bind(name)
            .execute(&mut *tx)
            .await?;
    }
    let deleted = sqlx::query(&format!("DELETE {OLD_BEFORE_CUTOFF}")).bind(cutoff).execute(&mut *tx).await?.rows_affected();
    tx.commit().await?;
    if deleted > 0 {
        // Not a prepared statement (raw_sql); the table name is fixed, never user input.
        sqlx::raw_sql("OPTIMIZE TABLE chores").execute(pool).await?;
    }
    Ok(deleted)
}
