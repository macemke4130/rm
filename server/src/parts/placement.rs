// Where an inventory item's installed copies are: "1 on Risa's Surly Cross-Check".
// Only parts on a bike now (removed_at NULL) count. The bike's name is built in SQL;
// CAST(... AS CHAR) keeps it text (CONCAT of mixed column types can come back as bytes).
use super::Part;
use serde::Serialize;
use sqlx::{MySqlPool, QueryBuilder};

#[derive(Serialize, sqlx::FromRow)]
pub struct OnBike {
    #[serde(skip)]
    pub part_id: i32,
    pub bike_id: i32,
    /// "Risa's Surly Cross-Check" (the nickname instead of brand and model, if it has one)
    pub bike: String,
    pub count: i64,
}

/// Fills in each item's `on_bikes`, with one query for all of them.
pub async fn attach(pool: &MySqlPool, parts: &mut [Part]) -> sqlx::Result<()> {
    if parts.is_empty() {
        return Ok(());
    }
    let mut query = QueryBuilder::new(
        "SELECT b.part_id, k.id AS bike_id,
            CAST(CONCAT(k.owner, '''s ', COALESCE(k.nickname, CONCAT(k.brand, ' ', k.model))) AS CHAR) AS bike, COUNT(*) AS count
         FROM bike_parts b JOIN bikes k ON k.id = b.bike_id WHERE b.removed_at IS NULL AND b.part_id IN (",
    );
    let mut ids = query.separated(", ");
    for part in parts.iter() {
        ids.push_bind(part.id);
    }
    query.push(") GROUP BY b.part_id, k.id ORDER BY bike");
    let rows: Vec<OnBike> = query.build_query_as().fetch_all(pool).await?;
    for row in rows {
        if let Some(part) = parts.iter_mut().find(|part| part.id == row.part_id) {
            part.on_bikes.push(row);
        }
    }
    Ok(())
}
