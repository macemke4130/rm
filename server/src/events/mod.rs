// Activity events: what each person did, for the other person's phone to show as a
// notification. Phones ask for new ones every ~15 minutes (routes/events.rs).
// Frequent chore events are left out for people who turned those alerts off.
use serde::Serialize;
use sqlx::MySqlPool;

mod frequent;
#[cfg(test)]
mod tests;

pub use frequent::{forget_frequent, record_frequent};

#[derive(Serialize, sqlx::FromRow)]
pub struct Event {
    pub id: i32,
    pub message: String,
}

/// Records an event. Best effort: a failure is logged, but never breaks the action
/// (adding milk shouldn't fail just because the notification couldn't be saved).
pub async fn record(pool: &MySqlPool, user_id: i32, message: String) {
    if let Err(error) = insert(pool, user_id, &message, false).await {
        eprintln!("could not record event: {error}");
    }
}

pub(super) async fn insert(pool: &MySqlPool, user_id: i32, message: &str, frequent: bool) -> sqlx::Result<()> {
    let message: String = message.chars().take(255).collect(); // the column's limit
    sqlx::query("INSERT INTO events (user_id, message, frequent) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(message)
        .bind(frequent)
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM events WHERE created_at < NOW() - INTERVAL 7 DAY").execute(pool).await?;
    Ok(())
}

/// The newest event id (0 if there are none).
pub async fn latest_id(pool: &MySqlPool) -> sqlx::Result<i32> {
    let id: i64 = sqlx::query_scalar("SELECT CAST(COALESCE(MAX(id), 0) AS SIGNED) FROM events").fetch_one(pool).await?;
    Ok(id as i32)
}

/// Events after `after`, up to `up_to`, done by anyone except `user_id`. Oldest first.
/// Frequent chore events unless `user_id` turned those alerts off.
pub async fn others_between(pool: &MySqlPool, after: i32, up_to: i32, user_id: i32) -> sqlx::Result<Vec<Event>> {
    let sql = "SELECT id, message FROM events WHERE id > ? AND id <= ? AND user_id <> ?
        AND (NOT frequent OR NOT EXISTS (SELECT 1 FROM user_settings s WHERE s.user_id = ? AND NOT s.frequent_alerts))
        ORDER BY id LIMIT 20";
    sqlx::query_as(sql)
        .bind(after)
        .bind(up_to)
        .bind(user_id)
        .bind(user_id)
        .fetch_all(pool)
        .await
}

/// "Milk", "Milk and Eggs", "Milk, Eggs and Bread", "Milk, Eggs and 3 more"
pub fn list_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        [first, second, third] => format!("{first}, {second} and {third}"),
        [first, second, rest @ ..] => format!("{first}, {second} and {} more", rest.len()),
    }
}
