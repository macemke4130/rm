// Parts reserved on repair tickets. Reserving takes one out of the inventory's free
// quantity straight away (so the inventory shows it "On repair ticket"); removing it from
// the ticket, or deleting the ticket, puts it back. Marking the ticket Done installs it.
use chrono::{DateTime, Utc};
use serde::Serialize;
use sqlx::{MySqlConnection, MySqlPool};

#[derive(Serialize, sqlx::FromRow)]
pub struct TicketPart {
    pub id: i32,
    pub ticket_id: i32,
    pub part_id: i32,
    pub name: String,
    pub brand: Option<String>,
    pub type_id: Option<i32>,
    pub type_name: Option<String>,
    pub condition: String,
    pub owner: String,
    pub position: Option<String>, // "front" / "rear" for positioned types
    pub installed_at: Option<DateTime<Utc>>,
}

pub const SELECT_TICKET_PART: &str = "SELECT r.id, r.ticket_id, r.part_id, i.name, i.brand, i.type_id, t.name AS type_name,
    CAST(p.part_condition AS CHAR) AS `condition`, CAST(p.owner AS CHAR) AS owner, CAST(r.position AS CHAR) AS position, r.installed_at
    FROM ticket_parts r JOIN parts p ON p.id = r.part_id JOIN items i ON i.id = p.item_id
    LEFT JOIN part_types t ON t.id = i.type_id";

/// Reserves one of an item on an unfinished ticket. Returns false if none are free.
pub async fn add(pool: &MySqlPool, ticket_id: i32, part_id: i32, position: Option<&str>) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    // FOR UPDATE: two phones can't both take the last one.
    let sql = "SELECT quantity FROM parts WHERE id = ? FOR UPDATE";
    let free: Option<i32> = sqlx::query_scalar(sql).bind(part_id).fetch_optional(&mut *tx).await?;
    if free.unwrap_or(0) < 1 {
        return Ok(false);
    }
    sqlx::query("UPDATE parts SET quantity = quantity - 1 WHERE id = ?").bind(part_id).execute(&mut *tx).await?;
    let sql = "INSERT INTO ticket_parts (ticket_id, part_id, position) VALUES (?, ?, ?)";
    sqlx::query(sql).bind(ticket_id).bind(part_id).bind(position).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(true)
}

/// Takes a reserved (not yet installed) part off a ticket, back into the inventory.
/// Returns the ticket id, or None if not found or already installed.
pub async fn remove(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<i32>> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT ticket_id, part_id FROM ticket_parts WHERE id = ? AND installed_at IS NULL FOR UPDATE";
    let Some((ticket_id, part_id)): Option<(i32, i32)> = sqlx::query_as(sql).bind(id).fetch_optional(&mut *tx).await? else {
        return Ok(None);
    };
    sqlx::query("UPDATE parts SET quantity = quantity + 1 WHERE id = ?").bind(part_id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM ticket_parts WHERE id = ?").bind(id).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Some(ticket_id))
}

/// Before a ticket is deleted: returns its reserved parts to the inventory.
/// (The rows themselves go with the ticket: ON DELETE CASCADE.)
pub async fn release_all(conn: &mut MySqlConnection, ticket_id: i32) -> sqlx::Result<()> {
    let sql = "UPDATE parts p SET p.quantity = p.quantity + (SELECT COUNT(*) FROM ticket_parts r
        WHERE r.part_id = p.id AND r.ticket_id = ? AND r.installed_at IS NULL)
        WHERE p.id IN (SELECT part_id FROM ticket_parts WHERE ticket_id = ? AND installed_at IS NULL)";
    sqlx::query(sql).bind(ticket_id).bind(ticket_id).execute(conn).await?;
    Ok(())
}
