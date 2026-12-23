// Editing and deleting items nobody has bought yet: fixing a typo, changing the quantity,
// or removing something added by mistake. Bought items are history and stay as they are.
use super::NewItem;
use sqlx::MySqlPool;

/// Returns rows matched: 0 if the item doesn't exist or was already bought.
pub async fn update(pool: &MySqlPool, id: i32, item: &NewItem) -> sqlx::Result<u64> {
    let sql = "UPDATE shopping_list SET item_name = ?, quantity = ?, notes = ?, priority = ?
        WHERE id = ? AND got_by IS NULL";
    let result = sqlx::query(sql)
        .bind(item.item_name.trim())
        .bind(item.quantity)
        .bind(&item.notes)
        .bind(item.priority)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

/// Returns rows deleted: 0 if the item doesn't exist or was already bought.
pub async fn delete_unbought(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM shopping_list WHERE id = ? AND got_by IS NULL";
    Ok(sqlx::query(sql).bind(id).execute(pool).await?.rows_affected())
}
