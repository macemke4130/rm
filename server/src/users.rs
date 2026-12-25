// Database queries for the users table.
use sqlx::MySqlPool;

// FromRow maps columns to fields by name.
#[derive(sqlx::FromRow)]
pub struct User {
    pub id: i32,
    pub email_address: String,
    /// argon2 hash of the password; an account without one can't log in.
    pub password_hash: Option<String>,
    pub display_name: Option<String>,
}

const SELECT_USER: &str = "SELECT id, email_address, password_hash, CAST(display_name AS CHAR) AS display_name FROM users";

pub async fn find_by_email(pool: &MySqlPool, email: &str) -> sqlx::Result<Option<User>> {
    sqlx::query_as(&format!("{SELECT_USER} WHERE email_address = ?")).bind(email).fetch_optional(pool).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<User>> {
    sqlx::query_as(&format!("{SELECT_USER} WHERE id = ?")).bind(id).fetch_optional(pool).await
}

/// Fails with a unique violation if another account has this email.
pub async fn set_email(pool: &MySqlPool, id: i32, email: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET email_address = ? WHERE id = ?").bind(email).bind(id).execute(pool).await?;
    Ok(())
}

pub async fn set_password_hash(pool: &MySqlPool, id: i32, hash: &str) -> sqlx::Result<()> {
    sqlx::query("UPDATE users SET password_hash = ? WHERE id = ?").bind(hash).bind(id).execute(pool).await?;
    Ok(())
}
