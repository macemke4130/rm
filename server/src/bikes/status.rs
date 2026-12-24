// Moving a ticket to a status. Done records who did the work and when; any other status
// clears that (so choosing one on a done ticket reopens it). A done ticket can't be edited.
use super::statuses::BikeStatus;
use sqlx::MySqlPool;

/// Returns rows matched: 0 if the ticket doesn't exist (or, when finishing, is already done).
pub async fn set(pool: &MySqlPool, id: i32, status: &BikeStatus, done_by: &str) -> sqlx::Result<u64> {
    let result = if status.stage == "done" {
        let sql = "UPDATE bike_tickets SET status = 'done', status_id = NULL, done_by = ?, done_at = NOW()
            WHERE id = ? AND status <> 'done'";
        sqlx::query(sql).bind(done_by).bind(id).execute(pool).await?
    } else {
        // Built-ins are stored as NULL (see the migration).
        let status_id = status.builtin_stage.is_none().then_some(status.id);
        let sql = "UPDATE bike_tickets SET status = ?, status_id = ?, done_by = NULL, done_at = NULL WHERE id = ?";
        sqlx::query(sql).bind(&status.stage).bind(status_id).bind(id).execute(pool).await?
    };
    Ok(result.rows_affected())
}
