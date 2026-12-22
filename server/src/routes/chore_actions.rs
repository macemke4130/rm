// Finishing and editing chores, and points totals. All require a login.
use crate::chores::{edit, finish, points, Chore};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::State, Json};

// POST /api/chores/{id}/done  ->  { "points": 15, "next_due": "..." or null }
pub async fn done(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
) -> Result<Json<finish::Finished>, AppError> {
    let finished = finish::finish(&state.pool, id, &user.name, state.timezone)
        .await?
        .ok_or(AppError::NotFound("Chore not found, or already finished"))?;
    let message = format!("{} finished {} (+{})", user.name, finished.chore_name, finished.points);
    events::record(&state.pool, user.id, message).await;
    Ok(Json(finished))
}

// PUT /api/chores/{id}  { ...same fields as adding..., "next_due": "2027-01-13" }
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(changes): Json<edit::EditChore>,
) -> Result<Json<Chore>, AppError> {
    changes.validate().map_err(AppError::BadRequest)?;
    edit::edit(&state.pool, id, changes, state.timezone)
        .await?
        .map(Json)
        .ok_or(AppError::NotFound("Chore not found, or already finished"))
}

// GET /api/chores/points  ->  [{ "name": "Mace", "points": 340 }, ...]
pub async fn totals(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<points::PointsTotal>>, AppError> {
    Ok(Json(points::totals(&state.pool).await?))
}
