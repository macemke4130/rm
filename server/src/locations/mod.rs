// Location sharing: data types here, database queries in queries.rs.
pub mod queries;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// A phone's report of where it is.
#[derive(Deserialize)]
pub struct NewLocation {
    pub latitude: f64,
    pub longitude: f64,
    // How far off the reading might be, in metres (phones report this).
    pub accuracy_m: Option<f32>,
}

impl NewLocation {
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(-90.0..=90.0).contains(&self.latitude) {
            return Err("Latitude must be between -90 and 90");
        }
        if !(-180.0..=180.0).contains(&self.longitude) {
            return Err("Longitude must be between -180 and 180");
        }
        if self.accuracy_m.is_some_and(|metres| metres < 0.0 || !metres.is_finite()) {
            return Err("Accuracy must be a positive number of metres");
        }
        Ok(())
    }
}

// Someone's most recent location, as sent to the interface.
#[derive(Serialize, sqlx::FromRow)]
pub struct LatestLocation {
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub accuracy_m: Option<f32>,
    pub recorded_at: DateTime<Utc>,
}
