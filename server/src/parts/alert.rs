// "Using a communal part" alerts: when a shared part goes on a bike, the other person is
// told. Personal parts and adding stock never alert.
use super::queries;
use crate::{auth::AuthUser, events};
use sqlx::MySqlPool;

/// Records one alert for any communal parts among `part_ids` just installed on `bike`.
pub async fn communal_used(pool: &MySqlPool, user: &AuthUser, part_ids: &[i32], bike: &str) -> sqlx::Result<()> {
    let mut names = Vec::new();
    for id in part_ids {
        if let Some(part) = queries::find(pool, *id).await? {
            if part.owner == "Communal" {
                names.push(part.label());
            }
        }
    }
    if !names.is_empty() {
        let message = format!("{} used communal {} on {bike}", user.name, events::list_names(&names));
        events::record(pool, user.id, message).await;
    }
    Ok(())
}
