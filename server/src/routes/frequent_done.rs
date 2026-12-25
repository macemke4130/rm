// Doing a frequent chore (points for whoever is logged in) and undoing it. Doing one
// records an alert that only reaches the other person if they turned those alerts on.
use crate::frequent::tap::{self, TapError, Tapped};
use crate::{auth::AuthUser, error::AppError, events, state::AppState};
use axum::{extract::Path, extract::Query, extract::State, http::StatusCode, Json};

// POST /api/frequent-chores/{id}/done  ->  { "chore_id": 81, "name": "Dishes", "points": 5 }
pub async fn done(State(state): State<AppState>, user: AuthUser, Path(id): Path<i32>) -> Result<Json<Tapped>, AppError> {
    let mut tapped = tap::tap(&state.pool, id, &user.name).await.map_err(|error| match error {
        TapError::NotFound => AppError::NotFound("Frequent chore not found"),
        TapError::TooSoon => AppError::BadRequest("You did this less than an hour ago"),
        TapError::Db(error) => error.into(),
    })?;
    events::record_frequent(&state.pool, user.id, message(&user.name, &tapped.name, tapped.points)).await;
    tapped.took_lead = crate::lead::check_logged(&state.pool, user.id, &user.name).await;
    Ok(Json(tapped))
}

#[derive(serde::Deserialize)]
pub struct UndoQuery {
    lead_event: Option<i32>, // the lead alert the tap made, to cancel
}

// DELETE /api/frequent-done/{chore_id}?lead_event=12  (your own tap, within 10 minutes)
pub async fn undo(State(state): State<AppState>, user: AuthUser, Path(chore_id): Path<i32>, Query(query): Query<UndoQuery>) -> Result<StatusCode, AppError> {
    let (name, points) = tap::undo(&state.pool, chore_id, &user.name)
        .await?
        .ok_or(AppError::BadRequest("Too late to undo that"))?;
    // Best effort, like recording it: the undo itself has already happened.
    if let Err(error) = events::forget_frequent(&state.pool, user.id, &message(&user.name, &name, points)).await {
        eprintln!("could not take back event: {error}");
    }
    if let Err(error) = crate::lead::undo(&state.pool, user.id, &user.name, query.lead_event).await {
        eprintln!("could not update the lead after undo: {error}");
    }
    Ok(StatusCode::NO_CONTENT)
}

/// "Mace did Dishes (+5)", the same text on doing and undoing so Undo can find it.
fn message(name: &str, chore: &str, points: i16) -> String {
    format!("{name} did {chore} (+{points})")
}
