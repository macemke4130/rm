// Adding, renaming, reordering and deleting ticket statuses.
use super::statuses::StatusInput;
use sqlx::MySqlPool;

/// Errors a person can fix, shown on the page.
pub const DUPLICATE: &str = "There's already a status with that name";

/// Adds a status at the end of the list (before Done). Returns its id.
pub async fn insert(pool: &MySqlPool, input: &StatusInput) -> sqlx::Result<i32> {
    let sql = "INSERT INTO bike_statuses (name, stage, position)
        SELECT ?, ?, COALESCE(MAX(position), 0) + 1 FROM bike_statuses";
    Ok(sqlx::query(sql).bind(&input.name).bind(&input.stage).execute(pool).await?.last_insert_id() as i32)
}

/// Renames a status; an added one can also change stage. Built-ins keep theirs.
/// Tickets already in it follow the new stage, so the queue stays right.
pub async fn update(pool: &MySqlPool, id: i32, input: &StatusInput) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    let sql = "UPDATE bike_statuses SET name = ?, stage = IF(builtin_stage IS NULL, ?, stage) WHERE id = ?";
    sqlx::query(sql).bind(&input.name).bind(&input.stage).bind(id).execute(&mut *tx).await?;
    let sql = "UPDATE bike_tickets t JOIN bike_statuses s ON s.id = t.status_id SET t.status = s.stage WHERE s.id = ?";
    sqlx::query(sql).bind(id).execute(&mut *tx).await?;
    tx.commit().await
}

/// Puts the statuses in this order (positions 1, 2, 3...). Ids not listed keep theirs.
pub async fn reorder(pool: &MySqlPool, ids: &[i32]) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    for (position, id) in ids.iter().enumerate() {
        sqlx::query("UPDATE bike_statuses SET position = ? WHERE id = ?")
            .bind(position as i32 + 1).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await
}

/// Deletes an added status that no ticket uses. Returns rows deleted.
pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM bike_statuses WHERE id = ? AND builtin_stage IS NULL
        AND NOT EXISTS (SELECT 1 FROM bike_tickets WHERE status_id = ?)";
    Ok(sqlx::query(sql).bind(id).bind(id).execute(pool).await?.rows_affected())
}
