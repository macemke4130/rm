// Saving an edited chore. Only unfinished chores change; finished ones are history.
use super::Chore;
use sqlx::MySqlPool;

pub async fn update(pool: &MySqlPool, chore: &Chore) -> sqlx::Result<()> {
    let (every_hours, day_of_week) = chore.repeat.to_columns();
    sqlx::query(
        "UPDATE chores SET chore_name = ?, notes = ?, points = ?, repeats_every_hours = ?,
         repeats_day_of_week = ?, date_due = ? WHERE id = ? AND done_by IS NULL",
    )
    .bind(chore.chore_name.trim())
    .bind(&chore.notes)
    .bind(chore.points)
    .bind(every_hours)
    .bind(day_of_week)
    .bind(chore.date_due)
    .bind(chore.id)
    .execute(pool)
    .await?;
    Ok(())
}
