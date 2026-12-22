// GET /api/me  ->  who the token belongs to. Handy for testing a login.
use crate::auth::AuthUser;
use axum::Json;
use serde_json::{json, Value};

// Because of the AuthUser argument, this only runs for logged-in requests.
pub async fn me(user: AuthUser) -> Json<Value> {
    Json(json!({ "id": user.id, "name": user.name }))
}
