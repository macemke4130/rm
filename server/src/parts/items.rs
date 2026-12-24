// Items: the product itself (name, brand, model/part number, type, UPC), shared by all its
// stock rows (the parts table). One UPC = one item. Editing an item changes it for every
// row, past installs included.
use super::item_input::ItemInput;
use serde::Serialize;
use sqlx::{MySqlConnection, MySqlPool};

#[derive(Serialize, sqlx::FromRow)]
pub struct Item {
    pub id: i32,
    pub name: String,
    pub brand: Option<String>,
    pub part_number: Option<String>,
    pub type_id: Option<i32>,
    pub type_name: Option<String>,
    pub type_positioned: Option<bool>,
    pub upc: Option<String>,
}

const SELECT_ITEM: &str = "SELECT i.id, i.name, i.brand, i.part_number, i.type_id, t.name AS type_name,
    t.positioned AS type_positioned, i.upc FROM items i LEFT JOIN part_types t ON t.id = i.type_id";

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<Item>> {
    sqlx::query_as(&format!("{SELECT_ITEM} WHERE i.id = ?")).bind(id).fetch_optional(pool).await
}

pub async fn with_upc(pool: &MySqlPool, upc: &str) -> sqlx::Result<Option<Item>> {
    sqlx::query_as(&format!("{SELECT_ITEM} WHERE i.upc = ?")).bind(upc).fetch_optional(pool).await
}

pub async fn insert(conn: &mut MySqlConnection, item: &ItemInput) -> sqlx::Result<i32> {
    let sql = "INSERT INTO items (name, brand, part_number, type_id, upc) VALUES (?, ?, ?, ?, ?)";
    let result = sqlx::query(sql).bind(&item.name).bind(&item.brand).bind(&item.part_number)
        .bind(item.type_id).bind(&item.upc).execute(conn).await?;
    Ok(result.last_insert_id() as i32)
}

pub async fn update(pool: &MySqlPool, id: i32, item: &ItemInput) -> sqlx::Result<()> {
    let sql = "UPDATE items SET name = ?, brand = ?, part_number = ?, type_id = ?, upc = ? WHERE id = ?";
    sqlx::query(sql).bind(&item.name).bind(&item.brand).bind(&item.part_number)
        .bind(item.type_id).bind(&item.upc).bind(id).execute(pool).await?;
    Ok(())
}

/// Deletes an item none of whose stock was ever reserved or installed (its rows go too).
/// Returns false if it has history.
pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT COUNT(*) FROM parts p WHERE p.item_id = ? AND (EXISTS (SELECT 1 FROM ticket_parts r WHERE r.part_id = p.id)
        OR EXISTS (SELECT 1 FROM bike_parts b WHERE b.part_id = p.id))";
    let used: i64 = sqlx::query_scalar(sql).bind(id).fetch_one(&mut *tx).await?;
    if used > 0 {
        return Ok(false);
    }
    sqlx::query("DELETE FROM parts WHERE item_id = ?").bind(id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM items WHERE id = ?").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}
