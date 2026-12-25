// The logged-in person's account, from Settings: see the email, change it, change the
// password. Both changes need the current password, so an unlocked phone left lying around
// can't take over the account. Logins elsewhere stay logged in (their tokens stay valid).
// A wrong current password is a 400, not a 401: a 401 would log the page out.
use crate::auth::{password, AuthUser};
use crate::{error::AppError, state::AppState, users};
use axum::{extract::State, Json};
use serde::Deserialize;
use serde_json::{json, Value};

const WRONG: AppError = AppError::BadRequest("Your current password is wrong");

/// The account, checked against the current password.
async fn unlocked(state: &AppState, user: &AuthUser, current: &str) -> Result<users::User, AppError> {
    let account = users::find(&state.pool, user.id).await?.ok_or(AppError::Unauthorized)?;
    if password::matches(&account, current) { Ok(account) } else { Err(WRONG) }
}

// GET /api/account  ->  { "email": "...", "name": "Mace" }
pub async fn get(State(state): State<AppState>, user: AuthUser) -> Result<Json<Value>, AppError> {
    let account = users::find(&state.pool, user.id).await?.ok_or(AppError::Unauthorized)?;
    Ok(Json(json!({ "email": account.email_address, "name": user.name })))
}

#[derive(Deserialize)]
pub struct EmailChange {
    email: String,
    current_password: String,
}

// PUT /api/account/email  { "email": "new@example.com", "current_password": "..." }
pub async fn email(State(state): State<AppState>, user: AuthUser, Json(body): Json<EmailChange>) -> Result<Json<Value>, AppError> {
    let email = body.email.trim();
    let (local, domain) = email.split_once('@').unwrap_or_default();
    if local.is_empty() || !domain.contains('.') || email.chars().count() > 255 || email.contains(char::is_whitespace) {
        return Err(AppError::BadRequest("That doesn't look like an email address"));
    }
    unlocked(&state, &user, &body.current_password).await?;
    users::set_email(&state.pool, user.id, email).await.map_err(|error| match error.as_database_error() {
        Some(e) if e.is_unique_violation() => AppError::BadRequest("Another account already uses that email"),
        _ => error.into(),
    })?;
    Ok(Json(json!({ "email": email })))
}

#[derive(Deserialize)]
pub struct PasswordChange {
    current_password: String,
    new_password: String,
}

// PUT /api/account/password  { "current_password": "...", "new_password": "..." }
pub async fn change_password(State(state): State<AppState>, user: AuthUser, Json(body): Json<PasswordChange>) -> Result<Json<Value>, AppError> {
    if !(8..=128).contains(&body.new_password.chars().count()) {
        return Err(AppError::BadRequest("The new password must be 8 to 128 characters"));
    }
    unlocked(&state, &user, &body.current_password).await?;
    users::set_password_hash(&state.pool, user.id, &password::hash(&body.new_password)?).await?;
    Ok(Json(json!({ "changed": true })))
}
