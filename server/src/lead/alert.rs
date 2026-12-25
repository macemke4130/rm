// The lead alert itself: recorded straight away, but held for up to 5 minutes so the new
// leader can add a message (release()). If they don't, it goes out with the fixed text
// alone when the hold runs out. A held alert also holds back later alerts until then (see
// events::latest_id), so phones never skip past it.
use sqlx::MySqlPool;

/// "You just lost the lead by 5 points." (one point: "by 1 point.")
fn fixed_text(gap: i64) -> String {
    format!("You just lost the lead by {gap} point{}.", if gap == 1 { "" } else { "s" })
}

/// Records the held alert; returns its event id.
pub async fn hold(pool: &MySqlPool, actor_id: i32, gap: i64) -> sqlx::Result<i32> {
    let sql = "INSERT INTO events (user_id, message, kind, hold_until) VALUES (?, ?, 'lead', NOW() + INTERVAL 5 MINUTE)";
    let result = sqlx::query(sql).bind(actor_id).bind(fixed_text(gap)).execute(pool).await?;
    Ok(result.last_insert_id() as i32)
}

/// Adds the new leader's message (if any) and sends it now. Returns false if it isn't
/// their held lead alert any more (sent already, or cancelled).
pub async fn release(pool: &MySqlPool, actor_id: i32, event_id: i32, custom: Option<&str>) -> sqlx::Result<bool> {
    let sql = "UPDATE events SET message = CONCAT(message, ?), hold_until = NULL
        WHERE id = ? AND user_id = ? AND kind = 'lead' AND hold_until > NOW()";
    let addition = custom.map(|text| format!(" {text}")).unwrap_or_default();
    let released = sqlx::query(sql).bind(addition).bind(event_id).bind(actor_id).execute(pool).await?.rows_affected() > 0;
    if let (true, Some(text)) = (released, custom) {
        let sql = "INSERT INTO user_settings (user_id, lead_message) VALUES (?, ?) ON DUPLICATE KEY UPDATE lead_message = VALUES(lead_message)";
        sqlx::query(sql).bind(actor_id).bind(text).execute(pool).await?;
    }
    Ok(released)
}

/// Deletes the actor's recent lead alert (undo). Returns whether there was one.
pub async fn cancel(pool: &MySqlPool, actor_id: i32, event_id: i32) -> sqlx::Result<bool> {
    let sql = "DELETE FROM events WHERE id = ? AND user_id = ? AND kind = 'lead' AND created_at > NOW() - INTERVAL 10 MINUTE";
    Ok(sqlx::query(sql).bind(event_id).bind(actor_id).execute(pool).await?.rows_affected() > 0)
}

pub async fn last_message(pool: &MySqlPool, user_id: i32) -> sqlx::Result<Option<String>> {
    let sql = "SELECT lead_message FROM user_settings WHERE user_id = ?";
    Ok(sqlx::query_scalar(sql).bind(user_id).fetch_optional(pool).await?.flatten())
}
