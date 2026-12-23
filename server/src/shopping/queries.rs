// Database queries for the shopping_list table.
use super::{NewItem, ShoppingItem};
use sqlx::MySqlPool;

// CAST turns the ENUM column into plain text so it maps onto a Rust String.
const SELECT_ITEM: &str = "SELECT id, item_name, quantity, notes, priority,
    CAST(added_by AS CHAR) AS added_by, date_added FROM shopping_list";

/// Items nobody has bought yet, most important first (same order as the old server).
pub async fn unbought(pool: &MySqlPool) -> sqlx::Result<Vec<ShoppingItem>> {
    let sql = format!("{SELECT_ITEM} WHERE got_by IS NULL ORDER BY priority DESC, date_added");
    sqlx::query_as(&sql).fetch_all(pool).await
}

/// Adds an item and returns it as stored.
pub async fn add(pool: &MySqlPool, item: &NewItem, added_by: &str) -> sqlx::Result<ShoppingItem> {
    let result = sqlx::query(
        "INSERT INTO shopping_list (item_name, quantity, notes, priority, added_by)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(item.item_name.trim())
    .bind(item.quantity)
    .bind(&item.notes)
    .bind(item.priority)
    .bind(added_by)
    .execute(pool)
    .await?;

    find(pool, result.last_insert_id() as i32).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<ShoppingItem> {
    let sql = format!("{SELECT_ITEM} WHERE id = ?");
    sqlx::query_as(&sql).bind(id).fetch_one(pool).await
}
