// Rides imported from a pasted copy of Strava's activities data. parse.rs reads the
// paste; queries.rs stores rides and answers "which Strava bikes aren't linked yet?".
pub mod parse;
#[cfg(test)]
mod parse_tests;
pub mod queries;

use chrono::{DateTime, Utc};
use serde::Serialize;

/// One ride, as read from the paste and as stored.
#[derive(Serialize, sqlx::FromRow, Debug, PartialEq)]
pub struct Ride {
    pub strava_id: i64,
    pub strava_bike_id: i64,
    pub name: String,
    pub sport_type: String,
    pub distance_m: i32,
    pub started_at: DateTime<Utc>,
}

/// A Strava bike that has rides but isn't linked to one of our bikes yet.
#[derive(Serialize, sqlx::FromRow)]
pub struct UnlinkedBike {
    pub strava_bike_id: i64,
    pub rides: i64,
    pub distance_m: i64,
    pub last_ride_name: String,
    pub last_ride_at: DateTime<Utc>,
    pub imported_by: String,
}
