// Marking shopping items as bought. Returns the names of the items that were changed,
// so the activity alert can say "Risa got Milk and Eggs".
use sqlx::{MySql, MySqlPool, QueryBuilder};

/// Marks the given items as bought by `got_by`, skipping any already bought.
pub async fn mark_got(pool: &MySqlPool, ids: &[i32], got_by: &str) -> sqlx::Result<Vec<String>> {
    // One transaction, and FOR UPDATE locks the rows: if both phones tick the same
    // item at once, only one of them changes it (and announces it).
    let mut tx = pool.begin().await?;

    let mut select = QueryBuilder::new("SELECT id, item_name FROM shopping_list WHERE got_by IS NULL AND id IN ");
    push_ids(&mut select, ids);
    select.push(" FOR UPDATE");
    let rows: Vec<(i32, String)> = select.build_query_as().fetch_all(&mut *tx).await?;
    if rows.is_empty() {
        return Ok(vec![]);
    }

    let found: Vec<i32> = rows.iter().map(|(id, _)| *id).collect();
    let mut update = QueryBuilder::new("UPDATE shopping_list SET got_by = ");
    update.push_bind(got_by);
    update.push(", date_complete = NOW() WHERE id IN ");
    push_ids(&mut update, &found);
    update.build().execute(&mut *tx).await?;

    tx.commit().await?;
    Ok(rows.into_iter().map(|(_, name)| name).collect())
}

/// Adds "(?, ?, ?)" with one bound "?" per id (sqlx can't bind a list to one "?").
fn push_ids(query: &mut QueryBuilder<'_, MySql>, ids: &[i32]) {
    query.push("(");
    let mut list = query.separated(", ");
    for id in ids {
        list.push_bind(*id);
    }
    query.push(")");
}
