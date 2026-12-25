// How a chores row is read from the database, and turned into a Chore.
use super::{schedule, Chore, Repeat};
use chrono::{DateTime, Timelike, Utc};
use chrono_tz::Tz;

// The old app stored "no date" as MySQL's zero date, which Rust's date types reject,
// so anything before 1971 is read as NULL. CAST turns ENUMs into plain text.
pub const SELECT_CHORE: &str = "SELECT id, chore_name, notes, points,
    repeats_every_hours, repeats_day_of_week, CAST(added_by AS CHAR) AS added_by,
    IF(date_due < '1971-01-01', NULL, date_due) AS date_due FROM chores";

#[derive(sqlx::FromRow)]
pub struct ChoreRow {
    id: i32,
    chore_name: String,
    notes: Option<String>,
    points: i16,
    repeats_every_hours: Option<i16>,
    repeats_day_of_week: Option<i16>,
    added_by: String,
    date_due: Option<DateTime<Utc>>,
    // Only selected by the list (LAST_DONE); other queries leave them out.
    #[sqlx(default)]
    last_done_by: Option<String>,
    #[sqlx(default)]
    last_done_at: Option<DateTime<Utc>>,
}

/// Extra columns for the list: the previous occurrence's finisher and time. Occurrences
/// aren't linked, so it's the latest finished row with the same name and repeat (renaming
/// a chore starts afresh). Frequent chore taps repeat "once", so they never match.
pub const LAST_DONE: &str = ",
    (SELECT CAST(d.done_by AS CHAR) FROM chores d WHERE d.done_by IS NOT NULL AND d.chore_name = chores.chore_name
        AND d.repeats_every_hours <=> chores.repeats_every_hours AND d.repeats_day_of_week <=> chores.repeats_day_of_week
        ORDER BY d.date_complete DESC, d.id DESC LIMIT 1) AS last_done_by,
    (SELECT IF(d.date_complete < '1971-01-01', NULL, d.date_complete) FROM chores d WHERE d.done_by IS NOT NULL AND d.chore_name = chores.chore_name
        AND d.repeats_every_hours <=> chores.repeats_every_hours AND d.repeats_day_of_week <=> chores.repeats_day_of_week
        ORDER BY d.date_complete DESC, d.id DESC LIMIT 1) AS last_done_at";

impl ChoreRow {
    pub fn into_chore(self, tz: Tz) -> Chore {
        Chore {
            repeat: Repeat::from_columns(self.repeats_every_hours, self.repeats_day_of_week),
            id: self.id,
            chore_name: self.chore_name,
            notes: self.notes,
            points: self.points,
            date_due: self.date_due.map(|due| fix_old_date(due, tz)),
            added_by: self.added_by,
            last_done_by: self.last_done_by,
            last_done_at: self.last_done_at,
        }
    }
}

/// The old app saved due dates as midnight UTC, meaning midnight at home on that date
/// (midnight UTC is 6pm the day before at home). New dates are real home midnights
/// (5 or 6am UTC), so exactly 00:00:00 UTC only ever comes from the old app.
fn fix_old_date(due: DateTime<Utc>, tz: Tz) -> DateTime<Utc> {
    if due.num_seconds_from_midnight() == 0 {
        schedule::start_of_day(due.date_naive(), tz)
    } else {
        due
    }
}
