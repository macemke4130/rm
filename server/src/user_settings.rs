// Per-person settings kept on the server, for things the server acts on. For now: whether
// someone wants alerts when the other person does a frequent chore (on unless turned off:
// a person with no row here gets them; the phone's background job gets alerts from the
// server, so the server filters them).
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Serialize, Deserialize)]
pub struct UserSettings {
    pub frequent_alerts: bool,
}

pub async fn get(pool: &MySqlPool, user_id: i32) -> sqlx::Result<UserSettings> {
    let sql = "SELECT frequent_alerts FROM user_settings WHERE user_id = ?";
    let found: Option<bool> = sqlx::query_scalar(sql).bind(user_id).fetch_optional(pool).await?;
    Ok(UserSettings { frequent_alerts: found.unwrap_or(true) })
}

pub async fn set(pool: &MySqlPool, user_id: i32, settings: &UserSettings) -> sqlx::Result<()> {
    let sql = "INSERT INTO user_settings (user_id, frequent_alerts) VALUES (?, ?)
        ON DUPLICATE KEY UPDATE frequent_alerts = VALUES(frequent_alerts)";
    sqlx::query(sql).bind(user_id).bind(settings.frequent_alerts).execute(pool).await?;
    Ok(())
}
