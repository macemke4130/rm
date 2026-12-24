// The editable list of part types ("Chain", "Tire: Front"). A part's type decides what it
// replaces when installed: a bike has at most one current part of each type.
use crate::bikes::required;
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct PartType {
    pub id: i32,
    pub name: String,
    /// Installing one asks front or rear (position.rs).
    pub positioned: bool,
    pub used: i64, // items of this type (only unused types can be deleted)
}

pub fn clean_name(name: String) -> Result<String, &'static str> {
    required(name, 60, "Type name is required", "Type name is too long")
}

pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<PartType>> {
    let sql = "SELECT t.id, t.name, t.positioned, (SELECT COUNT(*) FROM items i WHERE i.type_id = t.id) AS used
        FROM part_types t ORDER BY t.name";
    sqlx::query_as(sql).fetch_all(pool).await
}

pub async fn insert(pool: &MySqlPool, name: &str, positioned: bool) -> sqlx::Result<()> {
    sqlx::query("INSERT INTO part_types (name, positioned) VALUES (?, ?)").bind(name).bind(positioned).execute(pool).await?;
    Ok(())
}

/// Renaming changes it everywhere, past installs included. Returns rows matched.
pub async fn update(pool: &MySqlPool, id: i32, name: &str, positioned: bool) -> sqlx::Result<u64> {
    let sql = "UPDATE part_types SET name = ?, positioned = ? WHERE id = ?";
    Ok(sqlx::query(sql).bind(name).bind(positioned).bind(id).execute(pool).await?.rows_affected())
}

pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM part_types WHERE id = ? AND NOT EXISTS (SELECT 1 FROM items WHERE type_id = ?)";
    Ok(sqlx::query(sql).bind(id).bind(id).execute(pool).await?.rows_affected())
}
