// Reads the JSON copied from Strava's "My Activities" page (the training_activities
// request). Accepts the whole response ({ "models": [...] }) or just the list. Only the
// fields we need are taken; activities without a bike (runs, walks) are skipped.
use super::Ride;
use chrono::DateTime;
use serde_json::Value;

pub struct Parsed {
    pub rides: Vec<Ride>,
    pub without_bike: usize, // activities with no bike set
    pub pages: Option<Pages>, // from the "page", "perPage" and "total" next to "models"
}

/// Which page of Strava's list this was, so the page can say "page 1 of 3".
#[derive(serde::Serialize, Debug, PartialEq)]
pub struct Pages {
    pub page: u64,
    pub of: u64,
    pub activities: u64, // all activities, runs and walks included
}

fn pages(paste: &Value) -> Option<Pages> {
    let number = |key: &str| paste.get(key).and_then(Value::as_u64);
    let (page, per_page, total) = (number("page")?, number("perPage")?, number("total")?);
    Some(Pages { page, of: total.div_ceil(per_page.max(1)), activities: total })
}

pub fn parse(paste: &Value) -> Result<Parsed, &'static str> {
    let list = match paste {
        Value::Array(list) => list,
        _ => paste.get("models").and_then(Value::as_array).ok_or(NOT_STRAVA)?,
    };
    let mut parsed = Parsed { rides: Vec::new(), without_bike: 0, pages: pages(paste) };
    for activity in list {
        match activity.get("bike_id").and_then(Value::as_i64) {
            Some(bike) => parsed.rides.push(ride(activity, bike).ok_or(NOT_STRAVA)?),
            None => parsed.without_bike += 1,
        }
    }
    Ok(parsed)
}

const NOT_STRAVA: &str = "That doesn't look like Strava's activities data. Copy the whole response of the training_activities request.";

fn ride(activity: &Value, strava_bike_id: i64) -> Option<Ride> {
    let text = |key: &str| activity.get(key).and_then(Value::as_str);
    // Strava writes times like "2026-12-22T00:18:58+0000".
    let started_at = DateTime::parse_from_str(text("start_time")?, "%Y-%m-%dT%H:%M:%S%z").ok()?;
    Some(Ride {
        strava_id: activity.get("id").and_then(Value::as_i64)?,
        strava_bike_id,
        name: text("name").unwrap_or("Ride").chars().take(120).collect(),
        sport_type: text("sport_type").unwrap_or("Ride").chars().take(40).collect(),
        distance_m: activity.get("distance_raw").and_then(Value::as_f64)?.round() as i32,
        started_at: started_at.to_utc(),
    })
}
