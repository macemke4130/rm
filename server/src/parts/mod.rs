// The bike shop's parts inventory. An item is the product (name, brand, model, type, UPC;
// items.rs); its stock is rows in the parts table, each with a condition, owner, quantity,
// price each and location. The type (Chain, Tire...) decides what it replaces on a bike.
// Modules:
//   items.rs, item_input.rs, merge.rs   items: add, edit, delete, merge duplicates
//   input.rs, queries.rs, stock_delete.rs   stock rows (add stock, edit, list, delete)
//   installed.rs           an item's copies on bikes now
//   average.rs             an item's average price per piece
//   types.rs               the editable list of part types
//   reserve.rs             parts reserved on repair tickets
//   install.rs, remove.rs  putting parts on bikes and taking them off
//   on_bike.rs             a bike's parts, current and past
//   placement.rs           which bikes an item is on now (for the inventory)
//   position.rs            front or rear, for types that need it
//   upc.rs                 looking up a scanned barcode online
//   alert.rs               telling the other person a communal part was used
pub mod alert;
pub mod average;
pub mod input;
pub mod installed;
pub mod item_input;
pub mod items;
pub mod merge;
pub mod install;
pub mod on_bike;
pub mod on_ticket;
pub mod placement;
pub mod position;
pub mod queries;
pub mod remove;
pub mod reserve;
pub mod stock_delete;
pub mod types;
pub mod upc;

use serde::Serialize;

pub const CONDITIONS: [&str; 5] = ["new", "good", "fair", "for_parts", "unspecified"];
pub const OWNERS: [&str; 3] = ["Mace", "Risa", "Communal"];

/// One stock row, with its item's details, as the pages see it.
#[derive(Serialize, sqlx::FromRow)]
pub struct Part {
    pub id: i32,
    pub item_id: i32,
    pub name: String,
    pub brand: Option<String>,
    pub part_number: Option<String>,
    pub type_id: Option<i32>,
    pub type_name: Option<String>,
    /// The type needs front or rear when installed.
    pub type_positioned: Option<bool>,
    pub upc: Option<String>,
    pub condition: String,
    pub owner: String,
    /// Free to use. Reserved ones are counted in `reserved` instead.
    pub quantity: i32,
    pub reserved: i64,
    /// A ticket one of them is reserved on, for the "On repair ticket" link.
    pub reserved_ticket_id: Option<i32>,
    pub location: Option<String>,
    pub price_cents: Option<i32>,
    pub notes: Option<String>,
    /// Installed copies, by bike (placement.rs).
    #[sqlx(skip)]
    pub on_bikes: Vec<placement::OnBike>,
}

impl Part {
    /// "Shimano Ultegra chain", or just the name if the brand is already in it.
    pub fn label(&self) -> String {
        match &self.brand {
            Some(brand) if !self.name.to_lowercase().contains(&brand.to_lowercase()) => format!("{brand} {}", self.name),
            _ => self.name.clone(),
        }
    }
}
