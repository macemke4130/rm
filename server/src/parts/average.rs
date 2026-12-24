// An item's average price per piece, over every one we've bought that has a price: each
// stock row's price counts once per piece that came from it (still in stock, reserved on a
// ticket, on a bike, or used up and thrown away). Pieces taken off a bike and put back are
// already counted in stock, so those installs aren't counted again.
use sqlx::MySqlPool;

/// (average price in cents, how many pieces it's from); None if none had a price.
pub async fn for_item(pool: &MySqlPool, item_id: i32) -> sqlx::Result<Option<(i64, i64)>> {
    let sql = "SELECT CAST(ROUND(SUM(price_cents * n) / SUM(n)) AS SIGNED), CAST(SUM(n) AS SIGNED) FROM (
            SELECT p.price_cents, p.quantity
                + (SELECT COUNT(*) FROM ticket_parts r WHERE r.part_id = p.id AND r.installed_at IS NULL)
                + (SELECT COUNT(*) FROM bike_parts b WHERE b.part_id = p.id AND (b.removed_to IS NULL OR b.removed_to = 'discarded')) AS n
            FROM parts p WHERE p.item_id = ? AND p.price_cents IS NOT NULL) bought";
    let (average, count): (Option<i64>, Option<i64>) = sqlx::query_as(sql).bind(item_id).fetch_one(pool).await?;
    Ok(average.zip(count).filter(|(_, count)| *count > 0))
}
