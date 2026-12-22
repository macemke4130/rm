// GET /api/events?after=<id>  ->  { "latest_id": 42, "events": [{ "id": 41, "message": "..." }] }
// What the *other* person did since `after`. Without `after` (a phone's first check),
// it returns only latest_id, so a phone doesn't announce old history.
use crate::events::{self, Event};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Query, extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct EventsQuery {
    after: Option<i32>,
}

#[derive(Serialize)]
pub struct EventsResponse {
    latest_id: i32,
    events: Vec<Event>,
}

pub async fn list(
    State(state): State<AppState>,
    user: AuthUser,
    Query(query): Query<EventsQuery>,
) -> Result<Json<EventsResponse>, AppError> {
    // Read the newest id first, then fetch up to it: an event saved in between is
    // picked up next time instead of being skipped.
    let newest = events::latest_id(&state.pool).await?;
    let Some(after) = query.after else {
        return Ok(Json(EventsResponse { latest_id: newest, events: vec![] }));
    };
    let found = events::others_between(&state.pool, after, newest, user.id).await?;
    // At most 20 per check: if there were more, continue from the last one shown.
    let latest_id = match found.last() {
        Some(last) if found.len() == 20 => last.id,
        _ => newest.max(after),
    };
    Ok(Json(EventsResponse { latest_id, events: found }))
}
