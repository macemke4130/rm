// Shopping list endpoints. All require a login (the AuthUser argument).
use crate::shopping::{queries, NewItem, ShoppingItem};
use crate::{auth::AuthUser, error::AppError, state::AppState};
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
    Ok(Json(queries::add(&state.pool, &item, &user.name).await?))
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
    let updated = queries::mark_got(&state.pool, &body.ids, &user.name).await?;
    Ok(Json(json!({ "updated": updated })))
}
