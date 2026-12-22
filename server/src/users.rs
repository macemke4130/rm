// Database queries for the users table.
use sqlx::MySqlPool;

// FromRow maps columns to fields by name.
#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i32,
    // Plain text password, still used by the old Express server.
    pub password: String,
    pub password_hash: Option<String>,
    pub display_name: Option<String>,
}

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as(
        "SELECT id, password, password_hash, CAST(display_name AS CHAR) AS display_name
         FROM users WHERE email_address = ?",
    )
    .bind(email)
    .fetch_optional(pool)
    .await
}

pub async fn save_password_hash(pool: &MySqlPool, id: i32, hash: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?")
        .bind(hash)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}
