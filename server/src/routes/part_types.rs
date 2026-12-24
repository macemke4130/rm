// Part types (Chain, Tire: Front...): list, add, rename, delete unused. Each change
// returns the whole list, so the page can redraw it.
use crate::parts::types::{self, PartType};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

type List = Result<Json<Vec<PartType>>, AppError>;

#[derive(Deserialize)]
pub struct TypeInput {
    name: String,
    /// Installing one asks front or rear.
    #[serde(default)]
    positioned: bool,
}

fn taken(error: sqlx::Error) -> AppError {
    match error.as_database_error().is_some_and(|e| e.is_unique_violation()) {
        true => AppError::BadRequest("There's already a type with that name"),
        false => error.into(),
    }
}

// GET /api/part-types
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> List {
    Ok(Json(types::list(&state.pool).await?))
}

// POST /api/part-types  { "name": "Fork", "positioned": false }
pub async fn add(State(state): State<AppState>, _user: AuthUser, Json(input): Json<TypeInput>) -> List {
    let name = types::clean_name(input.name).map_err(AppError::BadRequest)?;
    types::insert(&state.pool, &name, input.positioned).await.map_err(taken)?;
    Ok(Json(types::list(&state.pool).await?))
}

// PUT /api/part-types/{id}  { "name": "Fork", "positioned": false }  (renames it everywhere, history included)
pub async fn rename(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>, Json(input): Json<TypeInput>) -> List {
    let name = types::clean_name(input.name).map_err(AppError::BadRequest)?;
    if types::update(&state.pool, id, &name, input.positioned).await.map_err(taken)? == 0 {
        return Err(AppError::NotFound("Type not found"));
    }
    Ok(Json(types::list(&state.pool).await?))
}

// DELETE /api/part-types/{id}
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> List {
    match types::delete_unused(&state.pool, id).await? {
        0 => Err(AppError::BadRequest("Only a type no part uses can be deleted")),
        _ => Ok(Json(types::list(&state.pool).await?)),
    }
}
