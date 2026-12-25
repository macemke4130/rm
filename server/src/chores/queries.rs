// Database queries for the chores table.
use super::row::{ChoreRow, LAST_DONE, SELECT_CHORE};
use super::Chore;
use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use sqlx::{mysql::MySqlExecutor, MySqlPool};

/// Chores nobody has finished yet, soonest first.
pub async fn unfinished(pool: &MySqlPool, tz: Tz) -> sqlx::Result<Vec<Chore>> {
    // LAST_DONE's columns go before SELECT_CHORE's "FROM chores".
    let select = SELECT_CHORE.replace(" FROM chores", &format!("{LAST_DONE} FROM chores"));
    let sql = format!("{select} WHERE done_by IS NULL ORDER BY date_due IS NULL, date_due");
    let rows: Vec<ChoreRow> = sqlx::query_as(&sql).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|row| row.into_chore(tz)).collect())
}

pub async fn find(pool: &MySqlPool, id: u64, tz: Tz) -> sqlx::Result<Chore> {
    let row: ChoreRow = sqlx::query_as(&format!("{SELECT_CHORE} WHERE id = ?")).bind(id).fetch_one(pool).await?;
    Ok(row.into_chore(tz))
}

pub async fn find_unfinished(pool: &MySqlPool, id: i32, tz: Tz) -> sqlx::Result<Option<Chore>> {
    let sql = format!("{SELECT_CHORE} WHERE id = ? AND done_by IS NULL");
    let row: Option<ChoreRow> = sqlx::query_as(&sql).bind(id).fetch_optional(pool).await?;
    Ok(row.map(|row| row.into_chore(tz)))
}

/// Adds an occurrence. Works with the pool or inside a transaction (any "executor").
pub async fn insert<'e>(
    db: impl MySqlExecutor<'e>,
    chore: &Chore,
    due: DateTime<Utc>,
    added_by: &str,
) -> sqlx::Result<u64> {
    let (every_hours, day_of_week) = chore.repeat.to_columns();
    let result = sqlx::query(
        "INSERT INTO chores (chore_name, notes, points, repeats_every_hours, repeats_day_of_week, added_by, date_due)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(chore.chore_name.trim())
    .bind(&chore.notes)
    .bind(chore.points)
    .bind(every_hours)
    .bind(day_of_week)
    .bind(added_by)
    .bind(due)
    .execute(db)
    .await?;
    Ok(result.last_insert_id())
}

/// Deletes a chore added by mistake. Finished ones are kept, since they hold points.
pub async fn delete_unfinished(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let result = sqlx::query("DELETE FROM chores WHERE id = ? AND done_by IS NULL").bind(id).execute(pool).await?;
    Ok(result.rows_affected())
}
