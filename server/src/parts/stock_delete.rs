// Deleting a stock row entered by mistake. Only a row that was never reserved or installed
// can go (otherwise it's history: set its quantity to 0). Deleting an item's last row
// deletes the item too, so the inventory never holds an item with nothing to show.
use sqlx::MySqlPool;

/// Returns how many rows were deleted (0 = it has history).
pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let mut tx = pool.begin().await?;
    let item_id: Option<i32> = sqlx::query_scalar("SELECT item_id FROM parts WHERE id = ? FOR UPDATE").bind(id).fetch_optional(&mut *tx).await?;
    let sql = "DELETE FROM parts WHERE id = ? AND NOT EXISTS (SELECT 1 FROM ticket_parts WHERE part_id = ?)
        AND NOT EXISTS (SELECT 1 FROM bike_parts WHERE part_id = ?)";
    let deleted = sqlx::query(sql).bind(id).bind(id).bind(id).execute(&mut *tx).await?.rows_affected();
    if deleted > 0 {
        let sql = "DELETE FROM items WHERE id = ? AND NOT EXISTS (SELECT 1 FROM parts WHERE item_id = ?)";
        sqlx::query(sql).bind(item_id).bind(item_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(deleted)
}
