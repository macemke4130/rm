// Frequent chores: an always-there menu of chores done too often to schedule ("Dishes",
// "Laundry"). Tapping one (tap.rs) saves an ordinary finished row in `chores` for whoever
// is logged in, so it counts in the points totals; the item stays on the menu. Each person
// can do each item at most once an hour (against double taps), and can undo a tap.
// The menu itself is in queries.rs; alerts are opt-in per person (crate::user_settings).
pub mod queries;
pub mod tap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// One menu item, with what the page shows about it.
#[derive(Serialize, sqlx::FromRow)]
pub struct FrequentChore {
    pub id: i32,
    pub name: String,
    pub points: i16,
    pub notes: Option<String>,
    /// All-time taps: the menu is sorted by this, most used first.
    pub uses: i64,
    pub last_done_at: Option<DateTime<Utc>>,
    pub last_done_by: Option<String>,
    /// Taps in the last 7 days, per person.
    pub mace_week: i64,
    pub risa_week: i64,
    /// The logged-in person's last tap (the page greys the button for an hour after).
    pub my_last_at: Option<DateTime<Utc>>,
}

/// What the page sends to add or edit a menu item.
#[derive(Deserialize)]
pub struct FrequentInput {
    pub name: String,
    #[serde(default = "ten")]
    pub points: i16,
    pub notes: Option<String>,
}

fn ten() -> i16 {
    10
}

impl FrequentInput {
    /// Same limits as other chores (they end up in the same `chores` columns).
    pub fn clean(self) -> Result<FrequentInput, &'static str> {
        crate::chores::validate::check_fields(&self.name, self.points, &self.notes)?;
        let notes = self.notes.map(|notes| notes.trim().to_string()).filter(|notes| !notes.is_empty());
        Ok(FrequentInput { name: self.name.trim().to_string(), notes, ..self })
    }
}
