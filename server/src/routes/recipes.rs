// Recipe endpoints: list, read, add, edit, delete. All require a login. Either person
// can edit or delete any recipe. Recipes never send activity alerts.
use crate::recipes::{input::RecipeInput, queries, Recipe, RecipeSummary};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

const NOT_FOUND: AppError = AppError::NotFound("Recipe not found");

// GET /api/recipes  ->  [{id, title}], A to Z
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<RecipeSummary>>, AppError> {
    Ok(Json(queries::list(&state.pool).await?))
}

// GET /api/recipes/{id}
pub async fn one(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<Json<Recipe>, AppError> {
    queries::find(&state.pool, id).await?.map(Json).ok_or(NOT_FOUND)
}

// POST /api/recipes  { "title": "Pancakes", "source": "https://...", "body": "<h2>...</h2>" }
pub async fn add(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<RecipeInput>,
) -> Result<Json<Recipe>, AppError> {
    let recipe = input.clean().map_err(AppError::BadRequest)?;
    let id = queries::insert(&state.pool, &recipe, &user.name).await?;
    queries::find(&state.pool, id).await?.map(Json).ok_or(NOT_FOUND)
}

// PUT /api/recipes/{id}  { ...same fields... }
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(input): Json<RecipeInput>,
) -> Result<Json<Recipe>, AppError> {
    let recipe = input.clean().map_err(AppError::BadRequest)?;
    queries::find(&state.pool, id).await?.ok_or(NOT_FOUND)?;
    queries::update(&state.pool, id, &recipe).await?;
    queries::find(&state.pool, id).await?.map(Json).ok_or(NOT_FOUND)
}

// DELETE /api/recipes/{id}
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match queries::delete(&state.pool, id).await? {
        true => Ok(StatusCode::NO_CONTENT),
        false => Err(NOT_FOUND),
    }
}
