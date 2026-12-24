// Bike shop: bikes, repair tickets and their labor line items.
// Bikes are here (SQL in queries.rs). Tickets: ticket.rs (types), ticket_queries.rs,
// status.rs (open / in progress / done). Labor: labor.rs (line items on a ticket) and
// tasks.rs (the shared list of common tasks). Notes are cleaned by crate::rich_text.
pub mod bike_input;
pub mod distance;
pub mod labor;
pub mod labor_note;
pub mod queries;
pub mod status;
pub mod status_edit;
pub mod statuses;
pub mod task_edit;
pub mod tasks;
pub mod ticket;
pub mod ticket_delete;
pub mod ticket_queries;

use serde::Serialize;

#[derive(Serialize, sqlx::FromRow)]
pub struct Bike {
    pub id: i32,
    pub owner: String,
    pub brand: String,
    pub model: String,
    pub year: Option<i16>,
    pub serial_number: Option<String>,
    pub nickname: Option<String>,
    pub color: Option<String>,
    pub retired: bool,
    pub strava_bike_id: Option<i64>,
    pub start_distance_m: i32,
    pub distance_m: i64, // start_distance_m + rides since (bikes/distance.rs)
}

impl Bike {
    /// How alerts name a bike: "Risa's Surly Cross-Check", or "Risa's gravel bike".
    pub fn label(&self) -> String {
        let name = self.nickname.clone().unwrap_or_else(|| format!("{} {}", self.brand, self.model));
        format!("{}'s {name}", self.owner)
    }
}

/// For `#[serde(default = "crate::bikes::yes")]`: a true/false field that's true when left out.
pub fn yes() -> bool {
    true
}

/// True for the two people who can own bikes and do work.
pub fn is_person(name: &str) -> bool {
    matches!(name, "Mace" | "Risa")
}

/// Trims text; empty becomes None. Errors if longer than `max` characters.
pub fn optional(text: Option<String>, max: usize, too_long: &'static str) -> Result<Option<String>, &'static str> {
    let text = text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    match text {
        Some(text) if text.chars().count() > max => Err(too_long),
        _ => Ok(text),
    }
}

/// Like `optional`, but the text must be there.
pub fn required(text: String, max: usize, missing: &'static str, too_long: &'static str) -> Result<String, &'static str> {
    optional(Some(text), max, too_long)?.ok_or(missing)
}
