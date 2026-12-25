// Activity events: what each person did, for the other person's phone to show as a
// notification. Phones ask for new ones every ~15 minutes (routes/events.rs).
// Events have a kind: plain activity, frequent chores and lead changes (crate::lead);
// the last two are left out for people who turned them off. A lead alert can be held
// for a few minutes (hold_until) while the new leader writes a message.
use serde::Serialize;
use sqlx::MySqlPool;

mod frequent;
mod names;
#[cfg(test)]
mod tests;

pub use frequent::{forget_frequent, record_frequent};
pub use names::list_names;

#[derive(Serialize, sqlx::FromRow)]
pub struct Event {
    pub id: i32,
    pub message: String,
}

/// Records an event. Best effort: a failure is logged, but never breaks the action
/// (adding milk shouldn't fail just because the notification couldn't be saved).
pub async fn record(pool: &MySqlPool, user_id: i32, message: String) {
    if let Err(error) = insert(pool, user_id, &message, "activity").await {
        eprintln!("could not record event: {error}");
    }
}

/// `kind`: "activity" or "frequent" (lead alerts are recorded by crate::lead::alert).
pub(super) async fn insert(pool: &MySqlPool, user_id: i32, message: &str, kind: &str) -> sqlx::Result<()> {
    let message: String = message.chars().take(255).collect(); // the column's limit
    sqlx::query("INSERT INTO events (user_id, message, kind) VALUES (?, ?, ?)")
        .bind(user_id)
        .bind(message)
        .bind(kind)
        .execute(pool)
        .await?;
    sqlx::query("DELETE FROM events WHERE created_at < NOW() - INTERVAL 7 DAY").execute(pool).await?;
    Ok(())
}

/// The newest event id a phone may move past (0 if there are none): just before the
/// oldest held event, if any, so phones come back for it once it's released.
pub async fn latest_id(pool: &MySqlPool) -> sqlx::Result<i32> {
    let sql = "SELECT CAST(LEAST(COALESCE(MAX(id), 0),
        COALESCE((SELECT MIN(id) - 1 FROM events WHERE hold_until > NOW()), 2147483647)) AS SIGNED) FROM events";
    let id: i64 = sqlx::query_scalar(sql).fetch_one(pool).await?;
    Ok(id as i32)
}

/// Events after `after`, up to `up_to`, done by anyone except `user_id`. Oldest first.
/// Frequent and lead events unless `user_id` turned those alerts off (no settings row = on).
pub async fn others_between(pool: &MySqlPool, after: i32, up_to: i32, user_id: i32) -> sqlx::Result<Vec<Event>> {
    let sql = "SELECT e.id, e.message FROM events e LEFT JOIN user_settings s ON s.user_id = ?
        WHERE e.id > ? AND e.id <= ? AND e.user_id <> ? AND (e.hold_until IS NULL OR e.hold_until <= NOW())
        AND (e.kind = 'activity' OR (e.kind = 'frequent' AND COALESCE(s.frequent_alerts, TRUE))
            OR (e.kind = 'lead' AND COALESCE(s.lead_alerts, TRUE)))
        ORDER BY e.id LIMIT 20";
    sqlx::query_as(sql)
        .bind(user_id)
        .bind(after)
        .bind(up_to)
        .bind(user_id)
        .fetch_all(pool)
        .await
}
