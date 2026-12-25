// Chore points lead changes. After anything that earns points (finishing a chore, a
// frequent chore tap), check() compares the totals with who last led (`chore_lead`). If
// the person acting just took the lead, the one passed gets "You just lost the lead by
// N points", held back a few minutes so the new leader can add a message (alert.rs).
// Ties change nothing: the last leader stays, so going tied → ahead still counts as a pass.
// Undoing a frequent tap cancels its alert and puts the lead back (undo()).
pub mod alert;
mod undo;

pub use undo::undo;

use crate::chores::points;
use serde::Serialize;
use sqlx::MySqlPool;

/// Sent back to the page when the person acting took the lead (it plays the reward
/// animation and asks for a message).
#[derive(Serialize)]
pub struct TookLead {
    pub event_id: i32,
    pub from: String,
    pub gap: i64,
    /// Their last message, to offer again.
    pub last_message: Option<String>,
}

/// check(), but best effort: a failure is logged and never breaks the chore action.
pub async fn check_logged(pool: &MySqlPool, actor_id: i32, actor: &str) -> Option<TookLead> {
    check(pool, actor_id, actor).await.unwrap_or_else(|error| {
        eprintln!("could not check the chore lead: {error}");
        None
    })
}

/// Updates who leads after `actor`'s action. Returns Some if `actor` just took the lead.
/// (If the other person took it, because `actor` gave them points, nobody is alerted.)
pub async fn check(pool: &MySqlPool, actor_id: i32, actor: &str) -> sqlx::Result<Option<TookLead>> {
    let mut tx = pool.begin().await?;
    // Locking the one row makes two phones' checks run one after the other.
    let last: Option<String> = sqlx::query_scalar("SELECT CAST(leader AS CHAR) FROM chore_lead WHERE id = 1 FOR UPDATE")
        .fetch_optional(&mut *tx).await?.flatten();
    let totals = points::totals(pool).await?;
    let (Some(top), Some(second)) = (totals.iter().max_by_key(|t| t.points), totals.iter().min_by_key(|t| t.points)) else {
        return Ok(None);
    };
    if top.points == second.points || last.as_deref() == Some(top.name.as_str()) {
        return Ok(None); // tied, or the same leader
    }
    sqlx::query("UPDATE chore_lead SET leader = ? WHERE id = 1").bind(&top.name).execute(&mut *tx).await?;
    tx.commit().await?;
    if top.name != actor {
        return Ok(None);
    }
    let gap = top.points - second.points;
    let event_id = alert::hold(pool, actor_id, gap).await?;
    let last_message = alert::last_message(pool, actor_id).await?;
    Ok(Some(TookLead { event_id, from: second.name.clone(), gap, last_message }))
}
