// What the interface sends to add a chore, e.g.
// { "chore_name": "Trash", "points": 15, "kind": "weekly", "weekday": 3 }
use super::{schedule, validate, Repeat};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use chrono_tz::Tz;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum NewRepeat {
    Once { due_date: NaiveDate }, // "2027-01-15"
    Weekly { weekday: u8 },       // 0 = Sunday
    Hours { every_hours: u16 },
}

#[derive(Deserialize)]
pub struct NewChore {
    pub chore_name: String,
    pub notes: Option<String>,
    #[serde(default = "ten")]
    pub points: i16,
    #[serde(flatten)]
    pub repeat: NewRepeat,
}

pub fn ten() -> i16 {
    10 // the database's default
}

impl NewChore {
    pub fn validate(&self) -> Result<(), &'static str> {
        validate::check_fields(&self.chore_name, self.points, &self.notes)?;
        let repeat = match self.repeat {
            NewRepeat::Once { .. } => Repeat::Once,
            NewRepeat::Weekly { weekday } => Repeat::Weekly { weekday },
            NewRepeat::Hours { every_hours } => Repeat::Hours { every_hours },
        };
        validate::check_repeat(repeat)
    }

    /// How it repeats, and when the first occurrence is due.
    pub fn schedule(&self, tz: Tz, now: DateTime<Utc>) -> (Repeat, DateTime<Utc>) {
        match self.repeat {
            NewRepeat::Once { due_date } => (Repeat::Once, schedule::start_of_day(due_date, tz)),
            NewRepeat::Weekly { weekday } => (Repeat::Weekly { weekday }, schedule::first_weekly(weekday, tz, now)),
            NewRepeat::Hours { every_hours } => {
                (Repeat::Hours { every_hours }, now + Duration::hours(every_hours as i64))
            }
        }
    }
}
