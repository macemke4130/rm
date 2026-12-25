// Finishing a chore: mark it done and, if it repeats, create the next occurrence.
// Both happen in one transaction, so a failure part-way can't lose a recurring chore.
use super::{queries, row, schedule};
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde::Serialize;
use sqlx::MySqlPool;

#[derive(Serialize)]
pub struct Finished {
    pub chore_name: String,
    pub points: i16,
    pub next_due: Option<DateTime<Utc>>,
    /// Set by the route if this put whoever finished it in the lead (crate::lead).
    pub took_lead: Option<crate::lead::TookLead>,
}

/// Returns None if the chore doesn't exist or someone already finished it.
pub async fn finish(pool: &MySqlPool, id: i32, done_by: &str, tz: Tz) -> sqlx::Result<Option<Finished>> {
    let now = Utc::now();
    let mut tx = pool.begin().await?;

    // FOR UPDATE locks the row until commit, so if both phones tap "Finished" at once,
    // the second waits, then finds it already done (and no duplicate gets created).
    let sql = format!("{} WHERE id = ? AND done_by IS NULL FOR UPDATE", row::SELECT_CHORE);
    let row: Option<row::ChoreRow> = sqlx::query_as(&sql).bind(id).fetch_optional(&mut *tx).await?;
    let Some(chore) = row.map(|row| row.into_chore(tz)) else {
        return Ok(None);
    };

    sqlx::query("UPDATE chores SET done_by = ?, date_complete = ? WHERE id = ?")
        .bind(done_by)
        .bind(now)
        .bind(id)
        .execute(&mut *tx)
        .await?;

    let next_due = schedule::next_due(chore.repeat, chore.date_due.unwrap_or(now), tz, now);
    if let Some(due) = next_due {
        queries::insert(&mut *tx, &chore, due, done_by).await?;
    }

    tx.commit().await?;
    Ok(Some(Finished { chore_name: chore.chore_name, points: chore.points, next_due, took_lead: None }))
}
