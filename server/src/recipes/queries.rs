// Database queries for the recipes table.
use super::{input::RecipeInput, Recipe, RecipeSummary};
use sqlx::MySqlPool;

/// Every recipe's title, A to Z. The page filters this list as you type.
pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<RecipeSummary>> {
    sqlx::query_as("SELECT id, title FROM recipes ORDER BY title").fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<Recipe>> {
    sqlx::query_as("SELECT id, title, source, body, CAST(added_by AS CHAR) AS added_by FROM recipes WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn insert(pool: &MySqlPool, recipe: &RecipeInput, added_by: &str) -> sqlx::Result<i32> {
    let result = sqlx::query("INSERT INTO recipes (title, source, body, added_by) VALUES (?, ?, ?, ?)")
        .bind(&recipe.title)
        .bind(&recipe.source)
        .bind(&recipe.body)
        .bind(added_by)
        .execute(pool)
        .await?;
    Ok(result.last_insert_id() as i32)
}

/// Returns false if there's no such recipe.
pub async fn update(pool: &MySqlPool, id: i32, recipe: &RecipeInput) -> sqlx::Result<bool> {
    let result = sqlx::query("UPDATE recipes SET title = ?, source = ?, body = ? WHERE id = ?")
        .bind(&recipe.title)
        .bind(&recipe.source)
        .bind(&recipe.body)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete(pool: &MySqlPool, id: i32) -> sqlx::Result<bool> {
    let result = sqlx::query("DELETE FROM recipes WHERE id = ?").bind(id).execute(pool).await?;
    Ok(result.rows_affected() > 0)
}
