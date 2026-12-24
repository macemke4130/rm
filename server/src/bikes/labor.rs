// Labor line items on a ticket: add, remove, tick off. Items can be ticked one at a time;
// ticking the first one moves an open ticket to "in progress".
use super::tasks;
use super::ticket::{Labor, NewLabor, Ticket};
use sqlx::{MySqlConnection, MySqlPool, QueryBuilder};

/// Fills in each ticket's labor list, with one query for all of them.
pub async fn attach(pool: &MySqlPool, tickets: &mut [Ticket]) -> sqlx::Result<()> {
    if tickets.is_empty() {
        return Ok(());
    }
    let mut query = QueryBuilder::new("SELECT l.id, l.ticket_id, t.name, l.note, CAST(l.done_by AS CHAR) AS done_by, l.done_at
        FROM bike_ticket_labor l JOIN bike_tasks t ON t.id = l.task_id WHERE l.ticket_id IN (");
    let mut ids = query.separated(", ");
    for ticket in tickets.iter() {
        ids.push_bind(ticket.id);
    }
    query.push(") ORDER BY l.id");
    let items: Vec<Labor> = query.build_query_as().fetch_all(pool).await?;
    for item in items {
        if let Some(ticket) = tickets.iter_mut().find(|ticket| ticket.id == item.ticket_id) {
            ticket.labor.push(item);
        }
    }
    Ok(())
}

/// Adds an item to a ticket (adding its task name to the shared list if it's new).
pub async fn add(conn: &mut MySqlConnection, ticket_id: i32, item: &NewLabor) -> sqlx::Result<()> {
    let task_id = tasks::ensure(&mut *conn, &item.name).await?;
    let sql = "INSERT INTO bike_ticket_labor (ticket_id, task_id, note) VALUES (?, ?, ?)";
    sqlx::query(sql).bind(ticket_id).bind(task_id).bind(&item.note).execute(conn).await?;
    Ok(())
}

/// Ticks an item off (`by` = who did it) or un-ticks it (None). Only on unfinished tickets.
/// Returns the ticket's id, or None if not found or the ticket is done.
pub async fn tick(pool: &MySqlPool, id: i32, by: Option<&str>) -> sqlx::Result<Option<i32>> {
    let sql = "SELECT l.ticket_id FROM bike_ticket_labor l JOIN bike_tickets k ON k.id = l.ticket_id
        WHERE l.id = ? AND k.status <> 'done'";
    let Some(ticket_id): Option<i32> = sqlx::query_scalar(sql).bind(id).fetch_optional(pool).await? else {
        return Ok(None);
    };
    let sql = "UPDATE bike_ticket_labor SET done_by = ?, done_at = IF(? IS NULL, NULL, NOW()) WHERE id = ?";
    sqlx::query(sql).bind(by).bind(by).bind(id).execute(pool).await?;
    if by.is_some() {
        // Any not-started status moves to the built-in In progress (status_id NULL).
        let sql = "UPDATE bike_tickets SET status = 'in_progress', status_id = NULL WHERE id = ? AND status = 'open'";
        sqlx::query(sql).bind(ticket_id).execute(pool).await?;
    }
    Ok(Some(ticket_id))
}

/// Removes an item from an unfinished ticket. Returns rows deleted.
pub async fn remove(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    let sql = "DELETE l FROM bike_ticket_labor l JOIN bike_tickets k ON k.id = l.ticket_id
        WHERE l.id = ? AND k.status <> 'done'";
    Ok(sqlx::query(sql).bind(id).execute(pool).await?.rows_affected())
}
