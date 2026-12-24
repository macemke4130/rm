// POST /api/shopping/bulk: adds a recipe's ingredients to the shopping list with a
// single activity alert ("Mace added Flour, Eggs and 3 more to the shopping list"),
// rather than one notification per item.
use crate::shopping::{bulk, NewItem};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct BulkRequest {
    items: Vec<String>,
    /// Saved as each item's notes, e.g. "For Pancakes".
    notes: Option<String>,
}

// { "items": ["2 cups flour", "3 eggs"], "notes": "For Pancakes" }
pub async fn add(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<BulkRequest>,
) -> Result<Json<Value>, AppError> {
    if body.items.is_empty() || body.items.len() > 50 {
        return Err(AppError::BadRequest("Choose 1 to 50 items"));
    }
    let notes = body.notes.map(|notes| notes.trim().to_string()).filter(|notes| !notes.is_empty());
    let items: Vec<NewItem> = body
        .items
        .iter()
        .map(|name| NewItem { item_name: name.trim().to_string(), quantity: 1, notes: notes.clone(), priority: 0 })
        .collect();
    for item in &items {
        item.validate().map_err(AppError::BadRequest)?;
    }
    bulk::add_all(&state.pool, &items, &user.name).await?;

    let names: Vec<String> = items.into_iter().map(|item| item.item_name).collect();
    let message = format!("{} added {} to the shopping list", user.name, events::list_names(&names));
    events::record(&state.pool, user.id, message).await;
    Ok(Json(json!({ "added": names.len() })))
}
