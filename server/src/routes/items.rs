// Items (the product: name, brand, model, type, UPC) and their page: the stock rows and the
// copies on bikes now. Adding stock to an item is in item_stock.rs.
use crate::parts::{average, installed, item_input::ItemInput, items, queries, Part};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};
use serde::Serialize;
use sqlx::MySqlPool;

pub const NOT_FOUND: AppError = AppError::NotFound("Item not found");

/// Everything the item page shows.
#[derive(Serialize)]
pub struct ItemPage {
    item: items::Item,
    stock: Vec<Part>,
    installed: Vec<installed::Installed>,
    /// Average price per piece over everything bought with a price, and how many that is.
    average_price_cents: Option<i64>,
    bought_with_price: i64,
}

pub async fn page(pool: &MySqlPool, id: i32) -> Result<Json<ItemPage>, AppError> {
    let item = items::find(pool, id).await?.ok_or(NOT_FOUND)?;
    let stock = queries::for_item(pool, id).await?;
    let installed = installed::for_item(pool, id).await?;
    let (average_price_cents, bought_with_price) = match average::for_item(pool, id).await? {
        Some((average, count)) => (Some(average), count),
        None => (None, 0),
    };
    Ok(Json(ItemPage { item, stock, installed, average_price_cents, bought_with_price }))
}

// GET /api/items/{id}
pub async fn one(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<ItemPage>, AppError> {
    page(&state.pool, id).await
}

// PUT /api/items/{id}  { "name", "brand", "part_number", "type_id", "upc" }  (every row changes)
pub async fn update(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<ItemInput>) -> Result<Json<ItemPage>, AppError> {
    let item = input.clean().map_err(AppError::BadRequest)?;
    items::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    items::update(&state.pool, id, &item).await.map_err(save_error)?;
    page(&state.pool, id).await
}

// DELETE /api/items/{id}  (only if none of it was ever on a ticket or a bike)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    items::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    match items::delete_unused(&state.pool, id).await? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(AppError::BadRequest("Some of this item has been on a ticket or a bike, so it's kept as history. Set its quantities to 0 instead.")),
    }
}

/// The page's mistakes, worded for it: an unknown type, or a UPC another item has.
pub fn save_error(error: sqlx::Error) -> AppError {
    match error.as_database_error() {
        Some(e) if e.is_foreign_key_violation() => AppError::BadRequest("Unknown part type"),
        Some(e) if e.is_unique_violation() => AppError::BadRequest("Another item already has this UPC"),
        _ => error.into(),
    }
}
