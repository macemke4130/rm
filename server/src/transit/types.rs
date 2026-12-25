// What the display gets: departures each way, and service alerts.
use serde::Serialize;

#[derive(Serialize, Clone)]
pub struct Departure {
    /// Seconds since 1970; the display counts down from it.
    pub time: i64,
    /// Tracked live (false: the timetable's time, no train tracked yet).
    pub live: bool,
    pub destination: String,
    pub route: String,
    /// None for a normal departure; otherwise NexTrip's word for it ("Skipped"...).
    pub problem: Option<String>,
}

#[derive(Serialize, Clone, PartialEq)]
pub struct Alert {
    pub text: String,
    pub stop_closed: bool,
}

#[derive(Serialize)]
pub struct Direction {
    pub label: &'static str,
    pub departures: Vec<Departure>,
}

#[derive(Serialize)]
pub struct Board {
    pub directions: Vec<Direction>,
    /// Service alerts from both platforms, each once.
    pub alerts: Vec<Alert>,
    /// True when Metro Transit couldn't be reached and this is the last good reply.
    pub stale: bool,
    /// Set when a platform has nothing to show because Metro Transit can't be reached.
    pub problem: Option<&'static str>,
}
