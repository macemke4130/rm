// Finishing and editing chores, and points totals. All require a login.
use crate::chores::{edit, finish, points, Chore};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct DoneBody {
    done_by: String, // "Mace" or "Risa": who gets the points
}

// POST /api/chores/{id}/done  { "done_by": "Risa" }  ->  { "points": 15, "next_due": ... }
// Without a body, the chore was done by whoever is logged in.
pub async fn done(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i32>,
    body: Option<Json<DoneBody>>,
) -> Result<Json<finish::Finished>, AppError> {
    let done_by = body.map_or(user.name.clone(), |Json(body)| body.done_by);
    if !matches!(done_by.as_str(), "Mace" | "Risa") {
        return Err(AppError::BadRequest("done_by must be Mace or Risa"));
    }
    let mut finished = finish::finish(&state.pool, id, &done_by, state.timezone)
        .await?
        .ok_or(AppError::NotFound("Chore not found, or already finished"))?;
    // Only the other person sees alerts, so "you" means them.
    let (name, chore, points) = (&user.name, &finished.chore_name, finished.points);
    let message = if done_by == user.name {
        format!("{name} finished {chore} (+{points})")
    } else {
        format!("{name} marked {chore} as done by you (+{points} for you)")
    };
    events::record(&state.pool, user.id, message).await;
    finished.took_lead = crate::lead::check_logged(&state.pool, user.id, &user.name).await;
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
