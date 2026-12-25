// Tests for reading NexTrip replies (a trimmed copy of a real one for 38th St Station).
use super::nextrip::parse;

const REPLY: &str = r#"{
  "stops": [{ "stop_id": 51414, "description": "38th St Station" }],
  "alerts": [{ "stop_closed": false, "alert_text": " Elevator out at Franklin Ave " }, { "stop_closed": false, "alert_text": "" }],
  "departures": [
    { "actual": true, "trip_id": "1", "departure_text": "5 Min", "departure_time": 1798238280,
      "description": "Mall of America", "route_id": "901", "route_short_name": "Blue", "direction_text": "SB",
      "schedule_relationship": "Scheduled" },
    { "actual": false, "trip_id": "2", "departure_text": "5:02", "departure_time": 1798239720,
      "description": "Mall of America", "route_short_name": "Blue", "schedule_relationship": "Skipped" }
  ]
}"#;

#[test]
fn reads_departures() {
    let data = parse(REPLY).unwrap();
    assert_eq!(data.departures.len(), 2);
    let first = &data.departures[0];
    assert_eq!((first.time, first.live, first.destination.as_str(), first.route.as_str()), (1798238280, true, "Mall of America", "Blue"));
    assert_eq!(first.problem, None); // "Scheduled" is normal
    assert!(!data.departures[1].live);
    assert_eq!(data.departures[1].problem.as_deref(), Some("Skipped"));
}

#[test]
fn keeps_real_alerts_trimmed() {
    let data = parse(REPLY).unwrap();
    assert_eq!(data.alerts.len(), 1);
    assert_eq!(data.alerts[0].text, "Elevator out at Franklin Ave");
}

#[test]
fn copes_with_an_empty_reply() {
    let data = parse("{}").unwrap();
    assert!(data.departures.is_empty() && data.alerts.is_empty());
}
