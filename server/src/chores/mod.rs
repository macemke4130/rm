// Chores. Each database row is one occurrence of a chore; finishing a recurring
// chore creates the next occurrence (finish.rs). Types here, SQL in queries.rs,
// due-date maths in schedule.rs, new-chore input in new_chore.rs, rows in row.rs.
pub mod defer;
pub mod edit;
pub mod finish;
pub mod new_chore;
pub mod points;
pub mod queries;
pub mod row;
pub mod schedule;
pub mod update;
#[cfg(test)]
mod schedule_tests;
pub mod validate;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// How a chore repeats. Stored in two columns, the same way the old app did:
/// one-time: repeats_every_hours = 0; weekly: repeats_day_of_week = 0-6 (Sunday = 0);
/// every N hours: repeats_every_hours = N.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Repeat {
    Once,
    Weekly { weekday: u8 },
    Hours { every_hours: u16 },
}

impl Repeat {
    pub fn from_columns(every_hours: Option<i16>, day_of_week: Option<i16>) -> Self {
        match (every_hours, day_of_week) {
            (_, Some(day)) if (0..=6).contains(&day) => Repeat::Weekly { weekday: day as u8 },
            (Some(hours), _) if hours > 0 => Repeat::Hours { every_hours: hours as u16 },
            _ => Repeat::Once,
        }
    }

    /// (repeats_every_hours, repeats_day_of_week)
    pub fn to_columns(self) -> (Option<i16>, Option<i16>) {
        match self {
            Repeat::Once => (Some(0), None),
            Repeat::Weekly { weekday } => (None, Some(weekday as i16)),
            Repeat::Hours { every_hours } => (Some(every_hours as i16), None),
        }
    }
}

/// One chore occurrence, as sent to the interface. `repeat` is flattened, so the JSON
/// has e.g. "kind": "weekly", "weekday": 3 alongside the other fields.
#[derive(Serialize)]
pub struct Chore {
    pub id: i32,
    pub chore_name: String,
    pub notes: Option<String>,
    pub points: i16,
    #[serde(flatten)]
    pub repeat: Repeat,
    pub date_due: Option<DateTime<Utc>>,
    pub added_by: String,
    /// Who finished the previous occurrence (the latest finished row with the same name
    /// and repeat), and when. Only filled in for the list (queries::unfinished).
    pub last_done_by: Option<String>,
    pub last_done_at: Option<DateTime<Utc>>,
}
