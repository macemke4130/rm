// Deleting an unfinished ticket (added by mistake). Its reserved parts go back into the
// inventory first; its labor and part rows go with it (ON DELETE CASCADE).
use crate::parts::reserve;
use sqlx::MySqlPool;

/// Returns rows deleted: 0 if not found or done.
pub async fn delete_unfinished(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT id FROM bike_tickets WHERE id = ? AND status <> 'done' FOR UPDATE";
    if sqlx::query_scalar::<_, i32>(sql).bind(id).fetch_optional(&mut *tx).await?.is_none() {
        return Ok(0);
    }
    reserve::release_all(&mut tx, id).await?;
    let deleted = sqlx::query("DELETE FROM bike_tickets WHERE id = ?").bind(id).execute(&mut *tx).await?.rows_affected();
    tx.commit().await?;
    Ok(deleted)
}
