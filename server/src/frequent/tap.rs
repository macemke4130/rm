// Doing a frequent chore (a finished row in `chores`, for the logged-in person), and
// undoing that shortly after.
use chrono::Utc;
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize)]
pub struct Tapped {
    /// The finished row, which Undo deletes.
    pub chore_id: i32,
    pub name: String,
    pub points: i16,
    /// Set by the route if this tap put them in the lead (crate::lead).
    pub took_lead: Option<crate::lead::TookLead>,
}

pub enum TapError {
    NotFound,
    TooSoon, // this person did it less than an hour ago
    Db(sqlx::Error),
}

impl From<sqlx::Error> for TapError {
    fn from(error: sqlx::Error) -> Self {
        TapError::Db(error)
    }
}

pub async fn tap(pool: &MySqlPool, id: i32, me: &str) -> Result<Tapped, TapError> {
    let mut tx = pool.begin().await?;
    // FOR UPDATE: two quick taps run one after the other, so the hour check sees the first.
    let sql = "SELECT name, points FROM frequent_chores WHERE id = ? FOR UPDATE";
    let (name, points): (String, i16) = sqlx::query_as(sql).bind(id).fetch_optional(&mut *tx).await?.ok_or(TapError::NotFound)?;
    let sql = "SELECT COUNT(*) FROM chores WHERE frequent_id = ? AND done_by = ? AND date_complete > NOW() - INTERVAL 1 HOUR";
    let recent: i64 = sqlx::query_scalar(sql).bind(id).bind(me).fetch_one(&mut *tx).await?;
    if recent > 0 {
        return Err(TapError::TooSoon);
    }
    // repeats_every_hours = 0 is how the old app stores "one time", so it reads as done.
    let now = Utc::now();
    let sql = "INSERT INTO chores (chore_name, points, repeats_every_hours, added_by, done_by, date_due, date_complete, frequent_id)
        VALUES (?, ?, 0, ?, ?, ?, ?, ?)";
    let result = sqlx::query(sql).bind(&name).bind(points).bind(me).bind(me).bind(now).bind(now).bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Tapped { chore_id: result.last_insert_id() as i32, name, points, took_lead: None })
}

/// Deletes one of my taps from the last 10 minutes. Returns it, or None if it isn't one.
pub async fn undo(pool: &MySqlPool, chore_id: i32, me: &str) -> sqlx::Result<Option<(String, i16)>> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT chore_name, points FROM chores WHERE id = ? AND frequent_id IS NOT NULL AND done_by = ?
        AND date_complete > NOW() - INTERVAL 10 MINUTE FOR UPDATE";
    let found: Option<(String, i16)> = sqlx::query_as(sql).bind(chore_id).bind(me).fetch_optional(&mut *tx).await?;
    if found.is_some() {
        sqlx::query("DELETE FROM chores WHERE id = ?").bind(chore_id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(found)
}
