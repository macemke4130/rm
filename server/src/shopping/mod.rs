// The shopping list: data types here, database queries in queries.rs, buying in got.rs,
// editing and deleting in edit.rs, adding several at once in bulk.rs.
pub mod bulk;
pub mod edit;
pub mod got;
pub mod queries;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// One item on the list, as sent to the web/app interface.
#[derive(Serialize, sqlx::FromRow)]
pub struct ShoppingItem {
    pub id: i32,
    pub item_name: String,
    pub quantity: i8, // MySQL TINYINT is -128..127, which is Rust's i8
    pub notes: Option<String>,
    pub priority: i8,
    pub added_by: String,
    pub date_added: Option<DateTime<Utc>>,
}

// What the interface sends to add an item. Missing fields get defaults.
#[derive(Deserialize)]
pub struct NewItem {
    pub item_name: String,
    #[serde(default = "one")]
    pub quantity: i8,
    pub notes: Option<String>,
    #[serde(default)]
    pub priority: i8,
}

fn one() -> i8 {
    1
}

impl NewItem {
    // Checks the limits the database columns would otherwise reject or cut off.
    pub fn validate(&self) -> Result<(), &'static str> {
        let name = self.item_name.trim();
        if name.is_empty() || name.chars().count() > 128 {
            return Err("Item name must be 1 to 128 characters");
        }
        if self.quantity < 1 {
            return Err("Quantity must be at least 1");
        }
        if self.notes.as_ref().is_some_and(|notes| notes.chars().count() > 1000) {
            return Err("Notes must be 1000 characters or fewer");
        }
        Ok(())
    }
}
