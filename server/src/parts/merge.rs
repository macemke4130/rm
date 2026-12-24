// Merging two items that are really the same part (e.g. the same chain entered twice
// without a UPC). The other item's stock rows move to this one, then it's deleted.
// This item keeps its details; it takes the other's UPC only if it has none.
use sqlx::MySqlPool;

/// Returns false if either item doesn't exist, or they're the same one.
pub async fn merge(pool: &MySqlPool, into: i32, from: i32) -> sqlx::Result<bool> {
    if into == from {
        return Ok(false);
    }
    let mut tx = pool.begin().await?;
    let sql = "SELECT COUNT(*) FROM items WHERE id IN (?, ?) FOR UPDATE";
    let found: i64 = sqlx::query_scalar(sql).bind(into).bind(from).fetch_one(&mut *tx).await?;
    if found != 2 {
        return Ok(false);
    }
    let upc: Option<String> = sqlx::query_scalar("SELECT upc FROM items WHERE id = ?").bind(from).fetch_one(&mut *tx).await?;
    sqlx::query("UPDATE parts SET item_id = ? WHERE item_id = ?").bind(into).bind(from).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM items WHERE id = ?").bind(from).execute(&mut *tx).await?;
    // After the delete, so the UPC is free to move (it's unique).
    sqlx::query("UPDATE items SET upc = COALESCE(upc, ?) WHERE id = ?").bind(upc).bind(into).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}
