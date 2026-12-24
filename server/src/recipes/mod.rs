// Recipes: data types here, the page's input and its checks in input.rs, database
// queries in queries.rs. Crossing off steps happens only on the page, so isn't stored.
pub mod input;
pub mod queries;

use serde::Serialize;

/// One line of the recipe list: just enough to show and search it.
#[derive(Serialize, sqlx::FromRow)]
pub struct RecipeSummary {
    pub id: i32,
    pub title: String,
}

/// A whole recipe, for its own page and the edit form.
#[derive(Serialize, sqlx::FromRow)]
pub struct Recipe {
    pub id: i32,
    pub title: String,
    pub source: Option<String>,
    pub body: Option<String>, // HTML, cleaned by rich_text.rs
    pub added_by: String,
}
