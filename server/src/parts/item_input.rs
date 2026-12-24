// What the page sends to add or edit an item (the product details shared by its stock).
use crate::bikes::{optional, required};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct ItemInput {
    pub name: String,
    pub brand: Option<String>,
    pub part_number: Option<String>,
    pub type_id: Option<i32>,
    pub upc: Option<String>,
}

impl ItemInput {
    /// Trims the text (empty optional text becomes NULL) and checks the limits.
    /// A UPC is stored as 12 digits when it's a 13-digit EAN with a leading 0.
    pub fn clean(self) -> Result<ItemInput, &'static str> {
        let mut upc = optional(self.upc, 14, "A UPC is at most 14 digits")?;
        if upc.as_ref().is_some_and(|upc| !upc.chars().all(|c| c.is_ascii_digit())) {
            return Err("A UPC is digits only");
        }
        if let Some(code) = upc.as_mut().filter(|code| code.len() == 13 && code.starts_with('0')) {
            code.remove(0);
        }
        Ok(ItemInput {
            name: required(self.name, 120, "Name is required", "Name is too long")?,
            brand: optional(self.brand, 60, "Brand is too long")?,
            part_number: optional(self.part_number, 60, "Model / part number is too long")?,
            upc,
            ..self
        })
    }
}
