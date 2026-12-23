// The shared list of common labor tasks ("Lube chain", "Install grips"), grouped by
// category. Typing a new task name on a ticket adds it here automatically.
use super::{optional, required};
use serde::{Deserialize, Serialize};
use sqlx::{MySqlConnection, MySqlPool};

#[derive(Serialize, sqlx::FromRow)]
pub struct Task {
    pub id: i32,
    pub name: String,
    pub category: Option<String>,
}

#[derive(Deserialize)]
pub struct NewTask {
    pub name: String,
    pub category: Option<String>,
}

pub fn clean_name(name: String) -> Result<String, &'static str> {
    required(name, 80, "Task name is required", "Task name is too long")
}

/// Grouped by category (tasks without one last), then by name.
pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<Task>> {
    sqlx::query_as("SELECT id, name, category FROM bike_tasks ORDER BY category IS NULL, category, name")
        .fetch_all(pool)
        .await
}

/// The id of the task with this name, adding it if it's new.
/// (LAST_INSERT_ID(id) is MySQL's way to get the existing row's id from an upsert.)
pub async fn ensure(conn: &mut MySqlConnection, name: &str) -> sqlx::Result<i32> {
    let sql = "INSERT INTO bike_tasks (name) VALUES (?) ON DUPLICATE KEY UPDATE id = LAST_INSERT_ID(id)";
    Ok(sqlx::query(sql).bind(name).execute(conn).await?.last_insert_id() as i32)
}

/// Adds a task to the list, or sets the category of an existing one.
pub async fn save(pool: &MySqlPool, task: NewTask) -> Result<(), crate::error::AppError> {
    let name = clean_name(task.name).map_err(crate::error::AppError::BadRequest)?;
    let category = optional(task.category, 40, "Category is too long").map_err(crate::error::AppError::BadRequest)?;
    let sql = "INSERT INTO bike_tasks (name, category) VALUES (?, ?) ON DUPLICATE KEY UPDATE category = VALUES(category)";
    sqlx::query(sql).bind(name).bind(category).execute(pool).await?;
    Ok(())
}

/// Deletes a task that no ticket has used. Returns rows deleted.
pub async fn delete_unused(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM bike_tasks WHERE id = ? AND NOT EXISTS (SELECT 1 FROM bike_ticket_labor WHERE task_id = ?)";
    Ok(sqlx::query(sql).bind(id).bind(id).execute(pool).await?.rows_affected())
}
