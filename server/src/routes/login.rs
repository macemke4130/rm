// POST /api/login  { "email": "...", "password": "..." }  ->  { "token": "...", "name": "Mace" }
use crate::auth::{password, token};
use crate::{error::AppError, state::AppState};
use axum::{extract::State, Json};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    token: String,
    name: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let user = password::check(&state.pool, &body.email, &body.password)
        .await?
        .ok_or(AppError::Unauthorized)?;

    // Accounts without a display_name (like old test accounts) can't use the new app.
    let name = user
        .display_name
        .ok_or(AppError::Forbidden("This account is not set up for the new app"))?;

    let token = token::create(user.id, &name, &state.jwt_secret)?;
    Ok(Json(LoginResponse { token, name }))
}
