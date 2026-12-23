// Adding and editing tasks on the Labor list page. Renaming a task renames it on every
// ticket that uses it too, because labor items point to the task rather than copying it.
use super::{optional, tasks::clean_name};
use crate::error::AppError;
use serde::Deserialize;
use sqlx::MySqlPool;

#[derive(Deserialize)]
pub struct TaskInput {
    pub name: String,
    pub category: Option<String>,
}

impl TaskInput {
    fn clean(self) -> Result<(String, Option<String>), AppError> {
        let name = clean_name(self.name).map_err(AppError::BadRequest)?;
        let category = optional(self.category, 40, "Category is too long").map_err(AppError::BadRequest)?;
        Ok((name, category))
    }
}

/// Adds a task to the list, or sets the category of an existing one with that name.
pub async fn save(pool: &MySqlPool, task: TaskInput) -> Result<(), AppError> {
    let (name, category) = task.clean()?;
    let sql = "INSERT INTO bike_tasks (name, category) VALUES (?, ?) ON DUPLICATE KEY UPDATE category = VALUES(category)";
    sqlx::query(sql).bind(name).bind(category).execute(pool).await?;
    Ok(())
}

/// Renames a task and/or changes its category.
pub async fn update(pool: &MySqlPool, id: i32, task: TaskInput) -> Result<(), AppError> {
    let (name, category) = task.clean()?;
    let sql = "UPDATE bike_tasks SET name = ?, category = ? WHERE id = ?";
    match sqlx::query(sql).bind(name).bind(category).bind(id).execute(pool).await {
        Ok(result) if result.rows_affected() == 0 => Err(AppError::NotFound("Task not found")),
        Ok(_) => Ok(()),
        // Names are unique (bike_tasks_name), so a rename can collide with another task.
        Err(error) if error.as_database_error().is_some_and(|e| e.is_unique_violation()) => {
            Err(AppError::BadRequest("Another task already has that name"))
        }
        Err(error) => Err(error.into()),
    }
}
