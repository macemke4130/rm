// Ticket statuses: the three built-ins (Open, In progress, Done) plus any added on the
// Statuses page or a ticket's page. See the migration for how stages work.
// Adding, renaming, reordering and deleting are in status_edit.rs.
use super::required;
use serde::{Deserialize, Serialize};
use sqlx::MySqlPool;

#[derive(Serialize, sqlx::FromRow)]
pub struct BikeStatus {
    pub id: i32,
    pub name: String,
    pub stage: String, // "open", "in_progress" or "done"
    /// The stage a built-in status stands for; None for added ones.
    pub builtin_stage: Option<String>,
    pub used: i64, // tickets with this status (only unused added ones can be deleted)
}

const SELECT_STATUS: &str = "SELECT s.id, s.name, CAST(s.stage AS CHAR) AS stage,
    CAST(s.builtin_stage AS CHAR) AS builtin_stage,
    (SELECT COUNT(*) FROM bike_tickets t WHERE t.status_id = s.id
        OR (t.status_id IS NULL AND t.status = s.builtin_stage)) AS used
    FROM bike_statuses s";

/// In menu order: by position, with Done always last.
pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<BikeStatus>> {
    sqlx::query_as(&format!("{SELECT_STATUS} ORDER BY s.stage = 'done', s.position, s.id")).fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<BikeStatus>> {
    sqlx::query_as(&format!("{SELECT_STATUS} WHERE s.id = ?")).bind(id).fetch_optional(pool).await
}

/// What the page sends to add or edit a status.
#[derive(Deserialize)]
pub struct StatusInput {
    pub name: String,
    /// "open" (not started) or "in_progress". Ignored for the built-ins.
    #[serde(default = "in_progress")]
    pub stage: String,
}

fn in_progress() -> String {
    "in_progress".into()
}

impl StatusInput {
    pub fn clean(self) -> Result<StatusInput, &'static str> {
        if !["open", "in_progress"].contains(&self.stage.as_str()) {
            return Err("A status counts as not started or in progress (only Done finishes a ticket)");
        }
        Ok(StatusInput { name: required(self.name, 40, "Status name is required", "Status name is too long")?, ..self })
    }
}
