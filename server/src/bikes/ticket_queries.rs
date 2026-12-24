// Database queries for repair tickets. Each ticket comes back with its labor items.
use super::labor;
use super::ticket::{Ticket, TicketInput};
use sqlx::MySqlPool;

// The status's name comes from its chosen status, or the built-in one for its stage
// (status_id NULL; see the bike_statuses migration).
const SELECT_TICKET: &str = "SELECT t.id, t.bike_id, CAST(t.status AS CHAR) AS status,
    COALESCE(s.id, b.id) AS status_id, COALESCE(s.name, b.name) AS status_name, t.notes, t.needed_by,
    CAST(t.requested_by AS CHAR) AS requested_by, t.created_at, CAST(t.done_by AS CHAR) AS done_by, t.done_at
    FROM bike_tickets t
    LEFT JOIN bike_statuses s ON s.id = t.status_id
    LEFT JOIN bike_statuses b ON b.builtin_stage = t.status";

pub enum Which {
    /// The repair queue: unfinished work, by needed-by date (undated last), then oldest first.
    Queue,
    /// One bike's work history, newest first.
    Bike(i32),
    One(i32),
}

pub async fn list(pool: &MySqlPool, which: Which) -> sqlx::Result<Vec<Ticket>> {
    let (filter, id) = match which {
        Which::Queue => ("WHERE t.status <> 'done' ORDER BY t.needed_by IS NULL, t.needed_by, t.created_at", None),
        Which::Bike(id) => ("WHERE t.bike_id = ? ORDER BY t.created_at DESC", Some(id)),
        Which::One(id) => ("WHERE t.id = ?", Some(id)),
    };
    let sql = format!("{SELECT_TICKET} {filter}");
    let mut query = sqlx::query_as(&sql);
    if let Some(id) = id {
        query = query.bind(id); // the queue has no "?" to fill in
    }
    let mut tickets: Vec<Ticket> = query.fetch_all(pool).await?;
    labor::attach(pool, &mut tickets).await?;
    Ok(tickets)
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<Ticket>> {
    Ok(list(pool, Which::One(id)).await?.pop())
}

/// Creates a ticket with its labor items, all or nothing. Returns its id.
pub async fn create(pool: &MySqlPool, input: &TicketInput, requested_by: &str) -> sqlx::Result<i32> {
    let mut tx = pool.begin().await?;
    let sql = "INSERT INTO bike_tickets (bike_id, notes, needed_by, requested_by) VALUES (?, ?, ?, ?)";
    let result = sqlx::query(sql).bind(input.bike_id).bind(&input.notes).bind(input.needed_by)
        .bind(requested_by).execute(&mut *tx).await?;
    let id = result.last_insert_id() as i32;
    for item in &input.labor {
        labor::add(&mut tx, id, item).await?;
    }
    tx.commit().await?;
    Ok(id)
}

/// Edits an unfinished ticket's bike, notes and date. Returns rows matched (0: not found or done).
pub async fn update(pool: &MySqlPool, id: i32, input: &TicketInput) -> sqlx::Result<u64> {
    let sql = "UPDATE bike_tickets SET bike_id = ?, notes = ?, needed_by = ? WHERE id = ? AND status <> 'done'";
    let result = sqlx::query(sql).bind(input.bike_id).bind(&input.notes).bind(input.needed_by)
        .bind(id).execute(pool).await?;
    Ok(result.rows_affected())
}

/// Deletes an unfinished ticket (its labor goes too: ON DELETE CASCADE).
pub async fn delete_unfinished(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE FROM bike_tickets WHERE id = ? AND status <> 'done'";
    Ok(sqlx::query(sql).bind(id).execute(pool).await?.rows_affected())
}
