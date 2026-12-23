// The shared list of labor tasks: list, add (or set a category), edit, delete unused.
use crate::bikes::task_edit::{self, TaskInput};
use crate::bikes::tasks::{self, Task};
use crate::{auth::AuthUser, error::AppError, state::AppState};
use axum::{extract::Path, extract::State, http::StatusCode, Json};

// GET /api/bike-tasks
pub async fn list(State(state): State<AppState>, _user: AuthUser) -> Result<Json<Vec<Task>>, AppError> {
    Ok(Json(tasks::list(&state.pool).await?))
}

// POST /api/bike-tasks  { "name": "Install grips", "category": "Cockpit" }  ->  the whole list
pub async fn save(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(task): Json<TaskInput>,
) -> Result<Json<Vec<Task>>, AppError> {
    task_edit::save(&state.pool, task).await?;
    Ok(Json(tasks::list(&state.pool).await?))
}

// PUT /api/bike-tasks/{id}  { "name": "Install grips", "category": "Cockpit" }  ->  the whole list
pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i32>,
    Json(task): Json<TaskInput>,
) -> Result<Json<Vec<Task>>, AppError> {
    task_edit::update(&state.pool, id, task).await?;
    Ok(Json(tasks::list(&state.pool).await?))
}

// DELETE /api/bike-tasks/{id}  (only a task no ticket has used)
pub async fn delete(State(state): State<AppState>, _user: AuthUser, Path(id): Path<i32>) -> Result<StatusCode, AppError> {
    match tasks::delete_unused(&state.pool, id).await? {
        0 => Err(AppError::BadRequest("This task is on a ticket, so it stays in the list (or it's already gone)")),
        _ => Ok(StatusCode::NO_CONTENT),
    }
}
