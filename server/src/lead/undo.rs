// Putting the lead right after a frequent chore tap is undone (see lead/mod.rs).
use super::alert;
use crate::chores::points;
use sqlx::MySqlPool;

/// After a frequent tap is undone: cancels its lead alert (if `event_id` is one) and
/// quietly sets who leads now: whoever is ahead, or on a tie, the person the tap had
/// passed. Never alerts (undoing shouldn't announce anything).
pub async fn undo(pool: &MySqlPool, actor_id: i32, actor: &str, event_id: Option<i32>) -> sqlx::Result<()> {
    let cancelled = match event_id {
        Some(id) => alert::cancel(pool, actor_id, id).await?,
        None => false,
    };
    let totals = points::totals(pool).await?;
    let (Some(top), Some(second)) = (totals.iter().max_by_key(|t| t.points), totals.iter().min_by_key(|t| t.points)) else {
        return Ok(());
    };
    let other = if actor == "Mace" { "Risa" } else { "Mace" };
    let leader = if top.points > second.points { Some(top.name.as_str()) } else if cancelled { Some(other) } else { None };
    if let Some(leader) = leader {
        sqlx::query("UPDATE chore_lead SET leader = ? WHERE id = 1").bind(leader).execute(pool).await?;
    }
    Ok(())
}
