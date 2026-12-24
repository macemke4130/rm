// Adding things to the inventory: a new item with its first stock, more stock of an item
// (merged into a row with the same condition, owner, price and location), and merging two
// items that turn out to be the same part. Adding stock never alerts.
use super::items::{page, save_error, ItemPage, NOT_FOUND};
use crate::parts::{input::StockInput, item_input::ItemInput, items, merge, queries};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct NewItem {
    item: ItemInput,
    stock: StockInput,
}

/// Where the stock went, so a page can then reserve it on a ticket or install it.
#[derive(Serialize)]
pub struct Added {
    item_id: i32,
    part_id: i32,
}

// POST /api/items  { "item": {...}, "stock": {...} }
pub async fn add(State(state): State<AppState>, _user: AuthUser, Json(input): Json<NewItem>) -> Result<Json<Added>, AppError> {
    let item = input.item.clean().map_err(AppError::BadRequest)?;
    let stock = input.stock.clean().map_err(AppError::BadRequest)?;
    let mut tx = state.pool.begin().await?;
    let item_id = items::insert(&mut tx, &item).await.map_err(save_error)?;
    let part_id = queries::add_stock(&mut tx, item_id, &stock).await?;
    tx.commit().await?;
    Ok(Json(Added { item_id, part_id }))
}

// POST /api/items/{id}/stock  { "condition", "owner", "quantity", "location", "price_cents", "notes" }
pub async fn add_stock(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<StockInput>) -> Result<Json<Added>, AppError> {
    let stock = input.clean().map_err(AppError::BadRequest)?;
    items::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    let mut conn = state.pool.acquire().await?;
    let part_id = queries::add_stock(&mut conn, id, &stock).await?;
    Ok(Json(Added { item_id: id, part_id }))
}

#[derive(Deserialize)]
pub struct MergeBody {
    from_item_id: i32,
}

// POST /api/items/{id}/merge  { "from_item_id": 7 }  (item 7's stock moves here; 7 is deleted)
pub async fn merge(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(body): Json<MergeBody>) -> Result<Json<ItemPage>, AppError> {
    if !merge::merge(&state.pool, id, body.from_item_id).await? {
        return Err(AppError::BadRequest("Pick a different item to merge"));
    }
    page(&state.pool, id).await
}
