// A repair ticket and its labor line items, and what the page sends to create or edit one.
use super::{labor_note, tasks};
use crate::rich_text::{self, Kind};
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(Serialize, sqlx::FromRow)]
pub struct Ticket {
    pub id: i32,
    pub bike_id: i32,
    pub status: String, // the stage: "open", "in_progress" or "done"
    pub status_id: Option<i32>, // the status chosen (bikes/statuses.rs)
    pub status_name: Option<String>,
    pub notes: Option<String>, // cleaned HTML (rich_text.rs)
    pub needed_by: Option<NaiveDate>,
    pub requested_by: String,
    pub created_at: DateTime<Utc>,
    pub done_by: Option<String>,
    pub done_at: Option<DateTime<Utc>>,
    #[sqlx(skip)] // filled in separately, from bike_ticket_labor
    pub labor: Vec<Labor>,
    #[sqlx(skip)] // filled in separately, from ticket_parts (parts/on_ticket.rs)
    pub parts: Vec<crate::parts::reserve::TicketPart>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Labor {
    pub id: i32,
    pub ticket_id: i32,
    pub name: String,
    pub note: Option<String>,
    pub done_by: Option<String>,
    pub done_at: Option<DateTime<Utc>>,
}

#[derive(Deserialize)]
pub struct NewLabor {
    pub name: String,
    pub note: Option<String>,
}

impl NewLabor {
    pub fn clean(self) -> Result<NewLabor, &'static str> {
        let name = tasks::clean_name(self.name)?;
        Ok(NewLabor { name, note: labor_note::clean(self.note)? })
    }
}

/// Creating a ticket sends labor too; editing one doesn't (labor has its own endpoints).
#[derive(Deserialize)]
pub struct TicketInput {
    pub bike_id: i32,
    pub notes: Option<String>,
    pub needed_by: Option<NaiveDate>,
    #[serde(default)]
    pub labor: Vec<NewLabor>,
    /// Creating: alert the other person ("Send notification of assigned bike").
    #[serde(default = "super::yes")]
    pub notify: bool,
}

impl TicketInput {
    pub fn clean(self) -> Result<TicketInput, &'static str> {
        if self.labor.len() > 40 {
            return Err("That's a lot of labor items: split it into two tickets");
        }
        let labor = self.labor.into_iter().map(NewLabor::clean).collect::<Result<_, _>>()?;
        Ok(TicketInput { notes: rich_text::clean(self.notes, Kind::Notes)?, labor, ..self })
    }
}
