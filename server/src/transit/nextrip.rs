// Reads one stop from NexTrip: GET https://svc.metrotransit.org/nextrip/{stop_id}.
// Only the fields the display needs are kept.
use super::{Alert, Departure};
use serde::Deserialize;
use std::time::Duration;

/// One platform's departures (soonest first, as NexTrip sends them) and alerts.
pub struct StopData {
    pub departures: Vec<Departure>,
    pub alerts: Vec<Alert>,
}

#[derive(Deserialize)]
struct Reply {
    #[serde(default)]
    departures: Vec<Raw>,
    #[serde(default)]
    alerts: Vec<RawAlert>,
}

#[derive(Deserialize)]
struct Raw {
    departure_time: i64,
    #[serde(default)]
    actual: bool,
    #[serde(default)]
    description: String,
    #[serde(default)]
    route_short_name: String,
    schedule_relationship: Option<String>,
}

#[derive(Deserialize)]
struct RawAlert {
    #[serde(default)]
    alert_text: String,
    #[serde(default)]
    stop_closed: bool,
}

pub async fn fetch(stop: u32) -> Result<StopData, String> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).build().map_err(|e| e.to_string())?;
    let url = format!("https://svc.metrotransit.org/nextrip/{stop}");
    let response = client.get(url).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    parse(&response.text().await.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Turns NexTrip's JSON into what the display needs (tested in nextrip_tests.rs).
pub fn parse(json: &str) -> serde_json::Result<StopData> {
    let reply: Reply = serde_json::from_str(json)?;
    let departures = reply.departures.into_iter().map(|raw| Departure {
        time: raw.departure_time,
        live: raw.actual,
        destination: raw.description,
        route: raw.route_short_name,
        // "Scheduled" is the normal case; anything else (e.g. "Skipped") is worth showing.
        problem: raw.schedule_relationship.filter(|status| status != "Scheduled"),
    });
    let alerts = reply.alerts.into_iter().filter(|alert| !alert.alert_text.trim().is_empty());
    Ok(StopData {
        departures: departures.collect(),
        alerts: alerts.map(|alert| Alert { text: alert.alert_text.trim().to_string(), stop_closed: alert.stop_closed }).collect(),
    })
}
