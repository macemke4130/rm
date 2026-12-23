// Serves the built website (web/dist) for any URL that isn't an API route.
//
// "Cache-Control: no-cache" tells browsers, and the phone app's WebView, to check with
// the server before reusing a saved copy of a page. Without it they guess how long a copy
// stays fresh, so after a deploy the phones could keep showing the old site for a while.
// The check is cheap: if nothing changed, the server answers "304 Not Modified" and the
// saved copy is used.
use axum::http::{header::CACHE_CONTROL, HeaderValue};
use tower_http::{services::ServeDir, set_header::SetResponseHeader};

pub fn service(dir: &str) -> SetResponseHeader<ServeDir, HeaderValue> {
    SetResponseHeader::if_not_present(ServeDir::new(dir), CACHE_CONTROL, HeaderValue::from_static("no-cache"))
}
