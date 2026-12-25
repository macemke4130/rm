// The frequent chores menu: list (with each item's stats), add, edit, delete.
use super::{FrequentChore, FrequentInput};
use sqlx::MySqlPool;

// Stats come from the finished `chores` rows each item has made (`frequent_id`).
const SELECT_FREQUENT: &str = "SELECT f.id, f.name, f.points, f.notes,
    (SELECT COUNT(*) FROM chores c WHERE c.frequent_id = f.id) AS uses,
    (SELECT MAX(c.date_complete) FROM chores c WHERE c.frequent_id = f.id) AS last_done_at,
    (SELECT CAST(c.done_by AS CHAR) FROM chores c WHERE c.frequent_id = f.id ORDER BY c.date_complete DESC, c.id DESC LIMIT 1) AS last_done_by,
    (SELECT COUNT(*) FROM chores c WHERE c.frequent_id = f.id AND c.done_by = 'Mace' AND c.date_complete > NOW() - INTERVAL 7 DAY) AS mace_week,
    (SELECT COUNT(*) FROM chores c WHERE c.frequent_id = f.id AND c.done_by = 'Risa' AND c.date_complete > NOW() - INTERVAL 7 DAY) AS risa_week,
    (SELECT MAX(c.date_complete) FROM chores c WHERE c.frequent_id = f.id AND c.done_by = ?) AS my_last_at
    FROM frequent_chores f";

/// The whole menu, most used first. `me` is the logged-in person's name.
pub async fn list(pool: &MySqlPool, me: &str) -> sqlx::Result<Vec<FrequentChore>> {
    let sql = format!("{SELECT_FREQUENT} ORDER BY uses DESC, f.name");
    sqlx::query_as(&sql).bind(me).fetch_all(pool).await
}

pub async fn find(pool: &MySqlPool, id: i32, me: &str) -> sqlx::Result<Option<FrequentChore>> {
    let sql = format!("{SELECT_FREQUENT} WHERE f.id = ?");
    sqlx::query_as(&sql).bind(me).bind(id).fetch_optional(pool).await
}

pub async fn insert(pool: &MySqlPool, input: &FrequentInput, added_by: &str) -> sqlx::Result<i32> {
    let sql = "INSERT INTO frequent_chores (name, points, notes, added_by) VALUES (?, ?, ?, ?)";
    let result = sqlx::query(sql).bind(&input.name).bind(input.points).bind(&input.notes).bind(added_by).execute(pool).await?;
    Ok(result.last_insert_id() as i32)
}

/// New points apply to future taps; past taps keep the points they earned.
pub async fn update(pool: &MySqlPool, id: i32, input: &FrequentInput) -> sqlx::Result<u64> {
    let sql = "UPDATE frequent_chores SET name = ?, points = ?, notes = ? WHERE id = ?";
    let result = sqlx::query(sql).bind(&input.name).bind(input.points).bind(&input.notes).bind(id).execute(pool).await?;
    Ok(result.rows_affected())
}

/// Removes it from the menu. Its finished rows stay (they're points), unlinked.
pub async fn delete(pool: &MySqlPool, id: i32) -> sqlx::Result<u64> {
    Ok(sqlx::query("DELETE FROM frequent_chores WHERE id = ?").bind(id).execute(pool).await?.rows_affected())
}
