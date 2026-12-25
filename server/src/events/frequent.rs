// Frequent chore events ("Mace did Dishes (+5)"): marked as such, so they skip
// people who turned those alerts off (see others_between), and taken back on Undo.
use super::insert;
use sqlx::MySqlPool;

/// Records a frequent chore event ("Mace did Dishes (+5)"), skipped for those who turned them off.
pub async fn record_frequent(pool: &MySqlPool, user_id: i32, message: String) {
    if let Err(error) = insert(pool, user_id, &message, "frequent").await {
        eprintln!("could not record event: {error}");
    }
}

/// Takes back a frequent chore event that was undone (if no phone has shown it yet, it never will).
pub async fn forget_frequent(pool: &MySqlPool, user_id: i32, message: &str) -> sqlx::Result<()> {
    let sql = "DELETE FROM events WHERE user_id = ? AND kind = 'frequent' AND message = ? AND created_at > NOW() - INTERVAL 10 MINUTE
        ORDER BY id DESC LIMIT 1";
    sqlx::query(sql).bind(user_id).bind(message).execute(pool).await?;
    Ok(())
}
