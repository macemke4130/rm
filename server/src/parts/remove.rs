// Taking a part off a bike: replaced by a new one of the same type, or just removed.
// It goes back into its item's stock (in the condition it's in now) or is
// thrown away. Either way the bike keeps the record, with the dates and distances.
use super::{input::StockInput, queries::add_stock, CONDITIONS};
use serde::Deserialize;
use sqlx::MySqlConnection;

/// What happened to a part that came off: `to` is "discarded" or a condition
/// ("good", "fair", ...) for one going back into the inventory.
#[derive(Deserialize, Clone)]
pub struct Fate {
    pub bike_part_id: i32,
    pub to: String,
}

/// Takes a part off. Unknown or missing fates keep the part (inventory, unspecified),
/// so nothing is thrown away by accident. Returns false if it wasn't on a bike.
pub async fn take_off(conn: &mut MySqlConnection, bike_part_id: i32, to: Option<&str>, distance_m: i64) -> sqlx::Result<bool> {
    let to = to.filter(|to| *to == "discarded" || CONDITIONS.contains(to)).unwrap_or("unspecified");
    let discarded = to == "discarded";
    let sql = "UPDATE bike_parts SET removed_at = NOW(), removed_distance_m = ?, removed_to = ?
        WHERE id = ? AND removed_at IS NULL";
    let done = sqlx::query(sql).bind(distance_m).bind(if discarded { "discarded" } else { "inventory" })
        .bind(bike_part_id).execute(&mut *conn).await?.rows_affected();
    if done == 0 {
        return Ok(false);
    }
    if !discarded {
        // Back into the item's stock: its condition now, one of it, owner and price as before
        // (added to a matching row if there is one).
        let sql = "SELECT p.item_id, CAST(p.owner AS CHAR), p.price_cents FROM bike_parts b JOIN parts p ON p.id = b.part_id WHERE b.id = ?";
        let (item_id, owner, price_cents): (i32, String, Option<i32>) = sqlx::query_as(sql).bind(bike_part_id).fetch_one(&mut *conn).await?;
        let stock = StockInput { condition: to.to_string(), owner, quantity: 1, location: None, price_cents, notes: Some("Taken off a bike".into()) };
        add_stock(&mut *conn, item_id, &stock).await?;
    }
    Ok(true)
}

/// Fate chosen for this part, if the page sent one.
pub fn fate_for(fates: &[Fate], bike_part_id: i32) -> Option<&str> {
    fates.iter().find(|fate| fate.bike_part_id == bike_part_id).map(|fate| fate.to.as_str())
}
