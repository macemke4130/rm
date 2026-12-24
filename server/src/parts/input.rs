// What the page sends to add or edit a stock row of an item: condition, owner, quantity,
// price each, location and notes.
use super::{CONDITIONS, OWNERS};
use crate::bikes::optional;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct StockInput {
    #[serde(default = "unspecified")]
    pub condition: String,
    #[serde(default = "communal")]
    pub owner: String,
    #[serde(default = "one")]
    pub quantity: i32,
    pub location: Option<String>,
    pub price_cents: Option<i32>,
    pub notes: Option<String>,
}

fn unspecified() -> String {
    "unspecified".into()
}
fn communal() -> String {
    "Communal".into()
}
fn one() -> i32 {
    1
}

impl StockInput {
    /// Trims the text (empty optional text becomes NULL) and checks the limits.
    pub fn clean(self) -> Result<StockInput, &'static str> {
        if !CONDITIONS.contains(&self.condition.as_str()) {
            return Err("Unknown condition");
        }
        if !OWNERS.contains(&self.owner.as_str()) {
            return Err("Owner must be Mace, Risa or Communal");
        }
        if !(0..=999).contains(&self.quantity) {
            return Err("Quantity must be 0 to 999");
        }
        if self.price_cents.is_some_and(|cents| !(0..=10_000_000).contains(&cents)) {
            return Err("Price looks wrong");
        }
        Ok(StockInput {
            location: optional(self.location, 60, "Location is too long")?,
            notes: optional(self.notes, 500, "Notes are too long")?,
            ..self
        })
    }
}
