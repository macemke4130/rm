// Stock rows of the inventory (each item's condition / owner / price / location rows):
// list them all, get, edit or delete one. New stock is added through items (item_stock.rs).
use crate::parts::{input::StockInput, queries, stock_delete, Part};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

const NOT_FOUND: AppError = AppError::NotFound("Part not found");

// GET /api/parts  (every row, with its item's details, A to Z)
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<Part>>, AppError> {
    Ok(Json(queries::list(&state.pool).await?))
}

// GET /api/parts/{id}
pub async fn one(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Part>, AppError> {
    queries::find(&state.pool, id).await?.map(Json).ok_or(NOT_FOUND)
}

// PUT /api/parts/{id}  { "condition", "owner", "quantity", ... }  (quantity = how many are in stock)
pub async fn update(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<StockInput>) -> Result<Json<Part>, AppError> {
    let stock = input.clean().map_err(AppError::BadRequest)?;
    queries::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    queries::update(&state.pool, id, &stock).await?;
    queries::find(&state.pool, id).await?.map(Json).ok_or(NOT_FOUND)
}

// DELETE /api/parts/{id}  (only a row never reserved or installed; otherwise set quantity to 0)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    queries::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    match stock_delete::delete_unused(&state.pool, id).await? {
        0 => Err(AppError::BadRequest("This stock has been on a ticket or a bike, so it's kept as history. Set its quantity to 0 instead.")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}
