// The Settings page's Database section: the storage meter and the cleanups.
use crate::storage::{self, cleanup::{self, Cleanup}, TableSize};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, Json};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Serialize)]
pub struct Storage {
    used_bytes: i64,
    limit_bytes: i64,
    /// Space used by the retired folks app (included in used_bytes, not in tables).
    folks_bytes: i64,
    tables: Vec<TableSize>,
    /// How many rows each cleanup would delete right now.
    shopping_cleanup: i64,
    rides_cleanup: i64,
    chores_cleanup: i64,
}

// GET /api/storage
pub async fn usage(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Storage>, AppError> {
    let (folks, tables): (Vec<TableSize>, Vec<TableSize>) =
        storage::tables(&state.pool).await?.into_iter().partition(|table| storage::FOLKS_TABLES.contains(&table.name.as_str()));
    let folks_bytes: i64 = folks.iter().map(|table| table.bytes).sum();
    Ok(Json(Storage {
        used_bytes: folks_bytes + tables.iter().map(|table| table.bytes).sum::<i64>(),
        limit_bytes: storage::LIMIT_BYTES,
        folks_bytes,
        tables,
        shopping_cleanup: cleanup::count(&state.pool, Cleanup::Shopping).await?,
        rides_cleanup: cleanup::count(&state.pool, Cleanup::Rides).await?,
        chores_cleanup: cleanup::count(&state.pool, Cleanup::Chores).await?,
    }))
}

// POST /api/cleanup/shopping, /api/cleanup/rides or /api/cleanup/chores  ->  { "deleted": 315 }
pub async fn run(State(state): State<AppState>, _user: AuthUser, Path(which): Path<Cleanup>) -> Result<Json<Value>, AppError> {
    let deleted = cleanup::run(&state.pool, which).await?;
    Ok(Json(json!({ "deleted": deleted })))
}
