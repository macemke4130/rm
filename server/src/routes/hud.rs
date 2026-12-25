// GET /api/hud/trains  ->  the kitchen heads up display's train board: the next departures
// each way from 38th Street Station, plus service alerts (crate::transit).
use crate::{auth::AuthUser, transit};
use axum::Json;

pub async fn trains(_user: AuthUser) -> Json<transit::Board> {
    Json(transit::board().await)
}
