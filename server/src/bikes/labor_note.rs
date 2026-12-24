// Changes the note on one labor item (e.g. "Rear" on "Change tube"), so notes can be
// added after picking several tasks at once. Only on unfinished tickets, like other edits.
use super::optional;
use sqlx::MySqlPool;

/// Trims the note (empty means no note) and checks the column's limit.
pub fn clean(note: Option<String>) -> Result<Option<String>, &'static str> {
    optional(note, 255, "A labor note is too long")
}

/// Returns the item's ticket id, or None if not found or the ticket is done.
pub async fn set(pool: &MySqlPool, id: i32, note: Option<&str>) -> sqlx::Result<Option<i32>> {
    let sql = "SELECT l.ticket_id FROM bike_ticket_labor l JOIN bike_tickets k ON k.id = l.ticket_id
        WHERE l.id = ? AND k.status <> 'done'";
    let Some(ticket_id): Option<i32> = sqlx::query_scalar(sql).bind(id).fetch_optional(pool).await? else {
        return Ok(None);
    };
    sqlx::query("UPDATE bike_ticket_labor SET note = ? WHERE id = ?").bind(note).bind(id).execute(pool).await?;
    Ok(Some(ticket_id))
}
