// Deferring a chore: skip this occurrence without doing it. No points; the same row just
// moves to the next due date, worked out exactly as finishing would (schedule::next_due,
// keeping the rhythm). One-time chores have no next date, so they can't be deferred.
use super::{row, schedule};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use sqlx::MySqlPool;

pub enum Deferred {
    To(DateTime<Utc>),
    NotFound, // doesn't exist, or already finished
    OneTime,
}

pub async fn defer(pool: &MySqlPool, id: i32, tz: Tz) -> sqlx::Result<Deferred> {
    let now = Utc::now();
    let mut tx = pool.begin().await?;
    // FOR UPDATE: if the other phone finishes it at the same moment, one waits for the other.
    let sql = format!("{} WHERE id = ? AND done_by IS NULL FOR UPDATE", row::SELECT_CHORE);
    let found: Option<row::ChoreRow> = sqlx::query_as(&sql).bind(id).fetch_optional(&mut *tx).await?;
    let Some(chore) = found.map(|row| row.into_chore(tz)) else {
        return Ok(Deferred::NotFound);
    };
    let Some(next) = schedule::next_due(chore.repeat, chore.date_due.unwrap_or(now), tz, now) else {
        return Ok(Deferred::OneTime);
    };
    sqlx::query("UPDATE chores SET date_due = ? WHERE id = ?").bind(next).bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Deferred::To(next))
}
