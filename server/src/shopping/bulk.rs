// Adds several items at once (a recipe's ingredients), in one transaction so either
// all of them are added or none are.
use super::NewItem;
use sqlx::MySqlPool;

pub async fn add_all(pool: &MySqlPool, items: &[NewItem], added_by: &str) -> sqlx::Result<()> {
    let mut tx = pool.begin().await?;
    for item in items {
        sqlx::query("INSERT INTO shopping_list (item_name, quantity, notes, priority, added_by) VALUES (?, ?, ?, ?, ?)")
            .bind(item.item_name.trim())
            .bind(item.quantity)
            .bind(&item.notes)
            .bind(item.priority)
            .bind(added_by)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await
}
