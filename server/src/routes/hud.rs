// The kitchen heads up display's live data, fetched and cached by our server:
// GET /api/hud/trains   the next departures each way from 38th Street Station (crate::transit)
// GET /api/hud/weather  current weather and forecast for 55406 (crate::weather), or
//                       {problem} when Open-Meteo is down and nothing recent is cached
use crate::{auth::AuthUser, error::AppError, transit, weather};
use axum::Json;
use serde_json::{json, Value};

pub async fn trains(_user: AuthUser) -> Json<transit::Board> {
    Json(transit::board().await)
}

pub async fn weather(_user: AuthUser) -> Result<Json<Value>, AppError> {
    let Some((data, stale)) = weather::weather().await else {
        return Ok(Json(json!({ "problem": "Couldn't reach the weather service" })));
    };
    let mut value = serde_json::to_value(&*data).map_err(|error| AppError::Internal(error.to_string()))?;
    value["stale"] = json!(stale);
    Ok(Json(value))
}
