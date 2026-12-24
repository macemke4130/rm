// Putting parts on a bike: from a ticket when it's marked Done, or straight from the
// inventory on the bike's page. A new part replaces the bike's current part of the same
// type at the same end (front/rear, for positioned types; remove.rs decides where the old
// one goes). The bike's distance is recorded.
use super::remove::{fate_for, take_off, Fate};
use sqlx::{MySqlConnection, MySqlPool};

/// Who installed it and the bike's distance then.
pub struct Install<'a> {
    pub bike_id: i32,
    pub by: &'a str,
    pub distance_m: i64,
    pub fates: &'a [Fate],
}

/// Installs one part (already taken out of the inventory's quantity).
async fn put_on(conn: &mut MySqlConnection, at: &Install<'_>, part_id: i32, ticket_id: Option<i32>, position: Option<&str>) -> sqlx::Result<()> {
    // <=> is MySQL's "equal, counting NULL = NULL", for types without a position.
    let sql = "SELECT b.id FROM bike_parts b JOIN parts p ON p.id = b.part_id JOIN items i ON i.id = p.item_id
        WHERE b.bike_id = ? AND b.removed_at IS NULL AND b.position <=> ?
        AND i.type_id = (SELECT n.type_id FROM parts q JOIN items n ON n.id = q.item_id WHERE q.id = ?)";
    let replaced: Vec<i32> = sqlx::query_scalar(sql).bind(at.bike_id).bind(position).bind(part_id).fetch_all(&mut *conn).await?;
    for old in replaced {
        take_off(&mut *conn, old, fate_for(at.fates, old), at.distance_m).await?;
    }
    let sql = "INSERT INTO bike_parts (bike_id, part_id, ticket_id, installed_by, installed_distance_m, position) VALUES (?, ?, ?, ?, ?, ?)";
    sqlx::query(sql).bind(at.bike_id).bind(part_id).bind(ticket_id).bind(at.by).bind(at.distance_m).bind(position).execute(conn).await?;
    Ok(())
}

/// A ticket was marked Done: installs its reserved parts. Returns their part ids.
pub async fn from_ticket(pool: &MySqlPool, ticket_id: i32, at: &Install<'_>) -> sqlx::Result<Vec<i32>> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT id, part_id, CAST(position AS CHAR) FROM ticket_parts WHERE ticket_id = ? AND installed_at IS NULL ORDER BY id FOR UPDATE";
    let rows: Vec<(i32, i32, Option<String>)> = sqlx::query_as(sql).bind(ticket_id).fetch_all(&mut *tx).await?;
    for (row, part_id, position) in &rows {
        put_on(&mut tx, at, *part_id, Some(ticket_id), position.as_deref()).await?;
        sqlx::query("UPDATE ticket_parts SET installed_at = NOW() WHERE id = ?").bind(row).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(rows.into_iter().map(|(_, part_id, _)| part_id).collect())
}

/// Installs one of an item straight from the inventory. Returns false if none are free.
pub async fn from_stock(pool: &MySqlPool, part_id: i32, position: Option<&str>, at: &Install<'_>) -> sqlx::Result<bool> {
    let mut tx = pool.begin().await?;
    let sql = "SELECT quantity FROM parts WHERE id = ? FOR UPDATE";
    let free: Option<i32> = sqlx::query_scalar(sql).bind(part_id).fetch_optional(&mut *tx).await?;
    if free.unwrap_or(0) < 1 {
        return Ok(false);
    }
    sqlx::query("UPDATE parts SET quantity = quantity - 1 WHERE id = ?").bind(part_id).execute(&mut *tx).await?;
    put_on(&mut tx, at, part_id, None, position).await?;
    tx.commit().await?;
    Ok(true)
}
