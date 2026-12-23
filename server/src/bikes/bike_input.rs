// What the page sends to add or edit a bike, and its checks.
use super::{is_person, optional, required};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct BikeInput {
    pub owner: String,
    pub brand: String,
    pub model: String,
    pub year: Option<i16>,
    pub serial_number: Option<String>,
    pub nickname: Option<String>,
    pub color: Option<String>,
    #[serde(default)]
    pub retired: bool,
}

impl BikeInput {
    /// Checks the fields and tidies them (trimmed; empty optional text becomes NULL).
    pub fn clean(self) -> Result<BikeInput, &'static str> {
        if !is_person(&self.owner) {
            return Err("owner must be Mace or Risa");
        }
        if self.year.is_some_and(|year| !(1900..=2100).contains(&year)) {
            return Err("Year looks wrong");
        }
        Ok(BikeInput {
            brand: required(self.brand, 60, "Brand is required", "Brand is too long")?,
            model: required(self.model, 60, "Model is required", "Model is too long")?,
            serial_number: optional(self.serial_number, 60, "Serial number is too long")?,
            nickname: optional(self.nickname, 60, "Nickname is too long")?,
            color: optional(self.color, 40, "Colour is too long")?,
            ..self
        })
    }
}
