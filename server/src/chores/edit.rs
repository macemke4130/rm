// Editing an unfinished chore, e.g.
// { "chore_name": "Trash", "points": 15, "kind": "weekly", "weekday": 3, "next_due": "2027-01-13" }
use super::{new_chore::ten, queries, schedule, update, validate, Chore, Repeat};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use chrono_tz::Tz;
use serde::Deserialize;
use sqlx::MySqlPool;

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;

#[derive(Deserialize)]
pub struct EditChore {
    pub chore_name: String,
    pub notes: Option<String>,
    #[serde(default = "ten")]
    pub points: i16,
    #[serde(flatten)]
    pub repeat: Repeat,
    pub next_due: NaiveDate,
}

impl EditChore {
    pub fn validate(&self) -> Result<(), &'static str> {
        validate::check_fields(&self.chore_name, self.points, &self.notes)?;
        validate::check_repeat(self.repeat)
    }

    /// The new due date. An unchanged date keeps the exact due time (so editing only
    /// the name doesn't move an every-2-days chore); weekly chores land on their weekday.
    fn due(&self, current: Option<DateTime<Utc>>, tz: Tz) -> DateTime<Utc> {
        let due = match current {
            Some(time) if schedule::local_date(time, tz) == self.next_due => time,
            _ => schedule::start_of_day(self.next_due, tz),
        };
        match self.repeat {
            Repeat::Weekly { weekday } => {
                let date = schedule::local_date(due, tz);
                if date.weekday().num_days_from_sunday() == weekday as u32 {
                    due
                } else {
                    schedule::start_of_day(schedule::on_or_after(date, weekday), tz)
                }
            }
            _ => due,
        }
    }
}

/// Returns the updated chore, or None if it doesn't exist or is already finished.
pub async fn edit(pool: &MySqlPool, id: i32, edit: EditChore, tz: Tz) -> sqlx::Result<Option<Chore>> {
    let Some(current) = queries::find_unfinished(pool, id, tz).await? else {
        return Ok(None);
    };
    let chore = Chore {
        date_due: Some(edit.due(current.date_due, tz)),
        chore_name: edit.chore_name,
        notes: edit.notes.filter(|notes| !notes.trim().is_empty()),
        points: edit.points,
        repeat: edit.repeat,
        ..current
    };
    update::update(pool, &chore).await?;
    Ok(Some(chore))
}
