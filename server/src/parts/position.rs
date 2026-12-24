// Front or rear: parts of a "positioned" type (tires, tubes, brakes, pads, rotors) need
// one when they go on a ticket or a bike; other parts never have one.
use sqlx::MySqlPool;

/// The position to store for this part: Some("front"/"rear") for positioned types (an
/// error if missing), None for the rest. The outer Result is the database's.
pub async fn check(pool: &MySqlPool, part_id: i32, position: Option<&str>) -> sqlx::Result<Result<Option<String>, &'static str>> {
    let sql = "SELECT COALESCE(t.positioned, FALSE) FROM parts p JOIN items i ON i.id = p.item_id LEFT JOIN part_types t ON t.id = i.type_id WHERE p.id = ?";
    let positioned: Option<bool> = sqlx::query_scalar(sql).bind(part_id).fetch_optional(pool).await?;
    Ok(match (positioned, position) {
        (None, _) => Err("Part not found"),
        (Some(true), Some(end @ ("front" | "rear"))) => Ok(Some(end.to_string())),
        (Some(true), _) => Err("Choose front or rear for this part"),
        (Some(false), _) => Ok(None),
    })
}
