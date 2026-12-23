// Tests for reading a pasted copy of Strava's activities data.
use super::parse::{parse, Pages};
use serde_json::json;

fn activity(id: i64, bike: Option<i64>) -> serde_json::Value {
    json!({ "id": id, "name": "Solstice ride", "sport_type": "Ride", "bike_id": bike,
            "start_time": "2026-12-22T00:18:58+0000", "distance_raw": 16764.4, "static_map": "https://..." })
}

#[test]
fn reads_the_fields_we_need() {
    let parsed = parse(&json!({ "models": [activity(21427110384, Some(19017264))] })).unwrap();
    let ride = &parsed.rides[0];
    assert_eq!((ride.strava_id, ride.strava_bike_id, ride.distance_m), (21427110384, 19017264, 16764));
    assert_eq!(ride.name, "Solstice ride");
    assert_eq!(ride.started_at.to_rfc3339(), "2026-12-22T00:18:58+00:00");
}

#[test]
fn skips_activities_without_a_bike() {
    let parsed = parse(&json!([activity(1, None), activity(2, Some(5))])).unwrap();
    assert_eq!((parsed.rides.len(), parsed.without_bike), (1, 1));
}

#[test]
fn rejects_other_pastes() {
    assert!(parse(&json!({ "hello": "world" })).is_err());
    assert!(parse(&json!({ "models": [{ "id": 1, "bike_id": 5 }] })).is_err()); // no distance or time
}

#[test]
fn reads_which_page_it_was() {
    let paste = json!({ "models": [], "page": 1, "perPage": 20, "total": 49 });
    assert_eq!(parse(&paste).unwrap().pages, Some(Pages { page: 1, of: 3, activities: 49 }));
    assert_eq!(parse(&json!([])).unwrap().pages, None); // just the list: no page info
}
