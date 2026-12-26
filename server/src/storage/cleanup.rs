// Deleting rows nobody needs, from the Settings page. Each cleanup can be counted first
// (so the page can say how many rows will go) and then run. Deleted rows leave free
// space inside the table that MySQL keeps for itself, so each run ends with
// OPTIMIZE TABLE, which rebuilds the table and gives that space back.
// Finished chores also bank their points first: see chores.rs.
use sqlx::MySqlPool;

/// Bought shopping items older than 30 days. Items the old app marked bought without a
/// date have the "zero date", which counts as older than anything, so they go too.
const OLD_SHOPPING: &str = "FROM shopping_list WHERE got_by IS NOT NULL AND date_complete < NOW() - INTERVAL 30 DAY";

/// Rides from before a bike's starting distance was set (the same rule as the distance sum
/// in bikes/queries.rs, so they never count towards it) that are also over 365 days old,
/// because the heads up display's miles count every ride of the last year
/// (rides::queries::last_year_by_owner). Unlinked rides are kept (the Import page still
/// needs them to ask which bike they are).
const OLD_RIDES: &str = "FROM bike_rides r JOIN bikes b ON b.strava_bike_id = r.strava_bike_id
    WHERE b.start_distance_at IS NOT NULL AND r.started_at <= b.start_distance_at
    AND r.started_at < NOW() - INTERVAL 365 DAY";

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cleanup {
    Shopping,
    Rides,
    Chores,
}

impl Cleanup {
    fn parts(self) -> (&'static str, &'static str, &'static str) {
        match self {
            // (rows to delete, DELETE target, table to optimize)
            Cleanup::Shopping => (OLD_SHOPPING, "", "shopping_list"),
            Cleanup::Rides => (OLD_RIDES, "r", "bike_rides"),
            Cleanup::Chores => (super::chores::OLD_CHORES, "", "chores"),
        }
    }
}

/// How many rows the cleanup would delete.
pub async fn count(pool: &MySqlPool, cleanup: Cleanup) -> sqlx::Result<i64> {
    let (rows, _, _) = cleanup.parts();
    sqlx::query_scalar(&format!("SELECT COUNT(*) {rows}")).fetch_one(pool).await
}

/// Deletes the rows, then gives the space back. Returns how many were deleted.
pub async fn run(pool: &MySqlPool, cleanup: Cleanup) -> sqlx::Result<u64> {
    if let Cleanup::Chores = cleanup {
        return super::chores::run(pool).await; // banks the points first
    }
    let (rows, target, table) = cleanup.parts();
    let deleted = sqlx::query(&format!("DELETE {target} {rows}")).execute(pool).await?.rows_affected();
    if deleted > 0 {
        // Not a prepared statement (raw_sql), and the table name is fixed above, never user input.
        sqlx::raw_sql(&format!("OPTIMIZE TABLE {table}")).execute(pool).await?;
    }
    Ok(deleted)
}
