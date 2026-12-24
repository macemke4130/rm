// What the page sends to add or edit a recipe, and its checks.
use crate::bikes::{optional, required};
use crate::rich_text::{self, Kind};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct RecipeInput {
    pub title: String,
    pub source: Option<String>,
    pub body: Option<String>,
}

impl RecipeInput {
    /// Trims the text, checks the limits and cleans the formatted instructions.
    pub fn clean(self) -> Result<RecipeInput, &'static str> {
        let source = optional(self.source, 500, "Source link is too long")?;
        // Only web links, so the page can safely open the source in the browser.
        if source.as_ref().is_some_and(|link| !link.starts_with("https://") && !link.starts_with("http://")) {
            return Err("Source must be a link starting with https://");
        }
        Ok(RecipeInput {
            title: required(self.title, 120, "Title is required", "Title is too long")?,
            source,
            body: rich_text::clean(self.body, Kind::Recipe)?,
        })
    }
}
