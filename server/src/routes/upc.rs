// GET /api/upc/{code}: what a scanned barcode is. Checks our own items first (a second box
// of the same chain goes to that item's page), then the free online lookup (parts/upc.rs).
use crate::parts::{items, items::Item, upc};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Serialize;

#[derive(Serialize)]
pub struct Lookup {
    upc: String,
    /// Our item with this barcode.
    existing: Option<Item>,
    /// From the online service, or null if it doesn't know the barcode (or wasn't asked).
    found: Option<upc::Found>,
    /// Set when the service couldn't be used; the page shows it and opens the form anyway.
    problem: Option<&'static str>,
}

pub async fn lookup(State(state): State<AppState>, _user: AuthUser, Path(code): Path<String>) -> Result<Json<Lookup>, AppError> {
    let mut code: String = code.chars().filter(|c| !c.is_whitespace()).collect();
    if code.is_empty() || code.len() > 14 || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::BadRequest("A UPC is up to 14 digits"));
    }
    // A 12-digit UPC read as a 13-digit EAN has a leading 0: one product, one number.
    if code.len() == 13 && code.starts_with('0') {
        code.remove(0);
    }
    let existing = items::with_upc(&state.pool, &code).await?;
    // Already have it: no need to spend one of the day's lookups.
    let (found, problem) = if existing.is_none() {
        match upc::lookup(&code).await {
            Ok(found) => (found, None),
            Err(problem) => (None, Some(problem)),
        }
    } else {
        (None, None)
    };
    Ok(Json(Lookup { upc: code, existing, found, problem }))
}
