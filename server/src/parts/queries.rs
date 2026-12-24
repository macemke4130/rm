// Database queries for stock rows (the parts table). Each row comes with its item's
// details (name, brand, type...), so pages can show a row on its own.
use super::{input::StockInput, placement, Part};
use sqlx::{MySqlConnection, MySqlPool};

// reserved: how many are on unfinished tickets (ticket_parts not yet installed).
const SELECT_PART: &str = "SELECT p.id, p.item_id, i.name, i.brand, i.part_number, i.type_id, t.name AS type_name,
    t.positioned AS type_positioned, i.upc,
    CAST(p.part_condition AS CHAR) AS `condition`, CAST(p.owner AS CHAR) AS owner, p.quantity,
    (SELECT COUNT(*) FROM ticket_parts r WHERE r.part_id = p.id AND r.installed_at IS NULL) AS reserved,
    (SELECT MIN(r.ticket_id) FROM ticket_parts r WHERE r.part_id = p.id AND r.installed_at IS NULL) AS reserved_ticket_id,
    p.location, p.price_cents, p.notes
    FROM parts p JOIN items i ON i.id = p.item_id LEFT JOIN part_types t ON t.id = i.type_id";

async fn fetch(pool: &MySqlPool, sql: String, id: Option<i32>) -> sqlx::Result<Vec<Part>> {
    let query = sqlx::query_as(&sql);
    let mut parts: Vec<Part> = match id { Some(id) => query.bind(id), None => query }.fetch_all(pool).await?;
    placement::attach(pool, &mut parts).await?; // the bikes each one is on now
    Ok(parts)
}

/// Every row, by item name. The inventory page groups them into items.
pub async fn list(pool: &MySqlPool) -> sqlx::Result<Vec<Part>> {
    fetch(pool, format!("{SELECT_PART} ORDER BY i.name, i.id, p.id"), None).await
}

pub async fn find(pool: &MySqlPool, id: i32) -> sqlx::Result<Option<Part>> {
    Ok(fetch(pool, format!("{SELECT_PART} WHERE p.id = ?"), Some(id)).await?.pop())
}

/// One item's stock rows, most in stock first.
pub async fn for_item(pool: &MySqlPool, item_id: i32) -> sqlx::Result<Vec<Part>> {
    fetch(pool, format!("{SELECT_PART} WHERE p.item_id = ? ORDER BY p.quantity = 0, p.id"), Some(item_id)).await
}

/// Adds stock to an item. A row with the same condition, owner, price and location just
/// gets the quantity added; anything different is a new row. Returns the row's id.
pub async fn add_stock(conn: &mut MySqlConnection, item_id: i32, stock: &StockInput) -> sqlx::Result<i32> {
    let sql = "SELECT id FROM parts WHERE item_id = ? AND part_condition = ? AND owner = ?
        AND price_cents <=> ? AND location <=> ? ORDER BY id LIMIT 1 FOR UPDATE";
    let same: Option<i32> = sqlx::query_scalar(sql).bind(item_id).bind(&stock.condition).bind(&stock.owner)
        .bind(stock.price_cents).bind(&stock.location).fetch_optional(&mut *conn).await?;
    if let Some(id) = same {
        let sql = "UPDATE parts SET quantity = LEAST(quantity + ?, 999) WHERE id = ?";
        sqlx::query(sql).bind(stock.quantity).bind(id).execute(&mut *conn).await?;
        return Ok(id);
    }
    let sql = "INSERT INTO parts (item_id, part_condition, owner, quantity, location, price_cents, notes) VALUES (?, ?, ?, ?, ?, ?, ?)";
    let result = sqlx::query(sql).bind(item_id).bind(&stock.condition).bind(&stock.owner).bind(stock.quantity)
        .bind(&stock.location).bind(stock.price_cents).bind(&stock.notes).execute(conn).await?;
    Ok(result.last_insert_id() as i32)
}

pub async fn update(pool: &MySqlPool, id: i32, stock: &StockInput) -> sqlx::Result<()> {
    let sql = "UPDATE parts SET part_condition = ?, owner = ?, quantity = ?, location = ?, price_cents = ?, notes = ? WHERE id = ?";
    sqlx::query(sql).bind(&stock.condition).bind(&stock.owner).bind(stock.quantity).bind(&stock.location)
        .bind(stock.price_cents).bind(&stock.notes).bind(id).execute(pool).await?;
    Ok(())
}
