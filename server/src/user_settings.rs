// Per-person settings kept on the server, for things the server acts on: whether someone
// wants alerts when the other person does a frequent chore, and when they lose the chore
// points lead. Both are on unless turned off (a person with no row here gets them); the
// phone's background job gets alerts from the server, so the server filters them.
// (user_settings.lead_message, the last lead message, is kept by crate::lead::alert.)
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct UserSettings {
    pub frequent_alerts: bool,
    pub lead_alerts: bool,
}

pub async fn get(pool: &MySqlPool, user_id: i32) -> sqlx::Result<UserSettings> {
    let sql = "SELECT frequent_alerts, lead_alerts FROM user_settings WHERE user_id = ?";
    let found: Option<UserSettings> = sqlx::query_as(sql).bind(user_id).fetch_optional(pool).await?;
    Ok(found.unwrap_or(UserSettings { frequent_alerts: true, lead_alerts: true }))
}

pub async fn set(pool: &MySqlPool, user_id: i32, settings: &UserSettings) -> sqlx::Result<()> {
    let sql = "INSERT INTO user_settings (user_id, frequent_alerts, lead_alerts) VALUES (?, ?, ?)
        ON DUPLICATE KEY UPDATE frequent_alerts = VALUES(frequent_alerts), lead_alerts = VALUES(lead_alerts)";
    sqlx::query(sql).bind(user_id).bind(settings.frequent_alerts).bind(settings.lead_alerts).execute(pool).await?;
    Ok(())
}
