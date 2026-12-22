// CORS: browsers block a page from calling an API on a different address unless
// the API says that page's address (its "origin") is allowed. The Android app's
// pages come from http://tauri.localhost, so this server has to allow that origin.
use axum::http::{header, HeaderValue, Method};
use tower_http::cors::CorsLayer;

pub fn layer(allowed_origins: &[String]) -> CorsLayer {
    let origins: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|origin| origin.parse().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
}
