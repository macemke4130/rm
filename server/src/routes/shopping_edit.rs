// Editing and deleting shopping items that haven't been bought yet. No alerts for these.
use crate::shopping::{edit, queries, NewItem, ShoppingItem};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

// PUT /api/shopping/{id}  { "item_name": "Oat milk", "quantity": 2, "notes": null, "priority": 1 }
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(item): Json<NewItem>,
) -> Result<Json<ShoppingItem>, AppError> {
    item.validate().map_err(AppError::BadRequest)?;
    if edit::update(&state.pool, id, &item).await? == 0 {
        return Err(AppError::NotFound("Item not found, or already bought"));
    }
    Ok(Json(queries::find(&state.pool, id).await?))
}

// DELETE /api/shopping/{id}
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match edit::delete_unbought(&state.pool, id).await? {
        0 => Err(AppError::NotFound("Item not found, or already bought")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}
