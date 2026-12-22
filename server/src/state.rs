// Things every route handler can access.
use chrono_tz::Tz;
use sqlx::MySqlPool;
use std::sync::Arc;

// Clone is cheap here: the pool is a shared handle, and Arc<str> shares
// one copy of the secret instead of copying the text for every request.
#[derive(Clone)]
pub struct AppState {
    pub pool: MySqlPool,
    pub jwt_secret: Arc<str>,
    // Home timezone, for working out which day chores are due.
    pub timezone: Tz,
}
