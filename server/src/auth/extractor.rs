// An "extractor": add `user: AuthUser` to a handler's arguments and axum will
// only call that handler if the request has a valid "Authorization: Bearer <token>" header.
use super::token;
use crate::{error::AppError, state::AppState};
use axum::{extract::FromRequestParts, http::header::AUTHORIZATION, http::request::Parts};

pub struct AuthUser {
    pub id: i32,
    pub name: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, AppError> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let claims = token::verify(token, &state.jwt_secret)?;
        Ok(AuthUser { id: claims.sub, name: claims.name })
    }
}
