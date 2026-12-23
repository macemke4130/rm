// Moving a ticket between open, in progress and done. Done records who did the work
// and when; reopening clears that. A done ticket can only be reopened, not edited.
use serde::Deserialize;
use sqlx::MySqlPool;

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Open,
    InProgress,
    Done,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::InProgress => "in_progress",
            Status::Done => "done",
        }
    }
}

/// Returns rows matched: 0 if the ticket doesn't exist (or, when finishing, is already done).
pub async fn set(pool: &MySqlPool, id: i32, status: Status, done_by: &str) -> sqlx::Result<u64> {
    let result = if status == Status::Done {
        let sql = "UPDATE bike_tickets SET status = 'done', done_by = ?, done_at = NOW() WHERE id = ? AND status <> 'done'";
        sqlx::query(sql).bind(done_by).bind(id).execute(pool).await?
    } else {
        let sql = "UPDATE bike_tickets SET status = ?, done_by = NULL, done_at = NULL WHERE id = ?";
        sqlx::query(sql).bind(status.as_str()).bind(id).execute(pool).await?
    };
    Ok(result.rows_affected())
}
