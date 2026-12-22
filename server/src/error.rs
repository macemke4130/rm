// One error type for every handler. axum turns it into an HTTP response
// via IntoResponse, so handlers can use `?` and still return clean JSON.
use axum::{http::StatusCode, response::IntoResponse, response::Response, Json};
use serde_json::json;

pub enum AppError {
    // The request data is invalid, e.g. an empty item name.
    BadRequest(&'static str),
    // Missing, wrong or expired login.
    Unauthorized,
    // The thing asked for doesn't exist (or is already finished).
    NotFound(&'static str),
    // Logged in, but not allowed (e.g. an account with no display_name).
    Forbidden(&'static str),
    // Something broke on our side. The message is logged, never sent to the client.
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(reason) => (StatusCode::BAD_REQUEST, reason),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized"),
            AppError::NotFound(reason) => (StatusCode::NOT_FOUND, reason),
            AppError::Forbidden(reason) => (StatusCode::FORBIDDEN, reason),
            AppError::Internal(detail) => {
                eprintln!("internal error: {detail}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong")
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

// Lets `?` convert database errors into AppError automatically.
impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        AppError::Internal(error.to_string())
    }
}
