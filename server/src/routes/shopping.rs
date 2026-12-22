// Shopping list endpoints. All require a login (the AuthUser argument).
use crate::shopping::{got::mark_got, queries, NewItem, ShoppingItem};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};

// GET /api/shopping
pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
) -> Result<Json<Vec<ShoppingItem>>, AppError> {
    Ok(Json(queries::unbought(&state.pool).await?))
}

// POST /api/shopping  { "item_name": "Milk", "quantity": 2, "notes": null, "priority": 0 }
pub async fn add(
    State(state): State<AppState>,
    user: AuthUser,
    Json(item): Json<NewItem>,
) -> Result<Json<ShoppingItem>, AppError> {
    item.validate().map_err(AppError::BadRequest)?;
    let added = queries::add(&state.pool, &item, &user.name).await?;
    let quantity = if added.quantity > 1 { format!(" × {}", added.quantity) } else { String::new() };
    let message = format!("{} added {}{quantity} to the shopping list", user.name, added.item_name);
    events::record(&state.pool, user.id, message).await;
    Ok(Json(added))
}

#[derive(Deserialize)]
pub struct GotRequest {
    ids: Vec<i32>,
}

// POST /api/shopping/got  { "ids": [12, 15] }
pub async fn got(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<GotRequest>,
) -> Result<Json<Value>, AppError> {
    if body.ids.is_empty() {
        return Err(AppError::BadRequest("No items given"));
    }
    let names = mark_got(&state.pool, &body.ids, &user.name).await?;
    if !names.is_empty() {
        let message = format!("{} got {}", user.name, events::list_names(&names));
        events::record(&state.pool, user.id, message).await;
    }
    Ok(Json(json!({ "updated": names.len() })))
}
