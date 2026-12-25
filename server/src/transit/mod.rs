// Live train departures for the kitchen heads up display, from Metro Transit's public
// NexTrip API (no key; no published rate limit). Our server fetches each stop at most
// every 30 seconds whoever is watching (cache.rs), and the display asks our server, so
// screens never call Metro Transit themselves. nextrip.rs reads one stop's reply.
mod cache;
mod nextrip;
#[cfg(test)]
mod nextrip_tests;
mod types;

pub use types::{Alert, Board, Departure, Direction};

/// 38th Street Station: one NexTrip stop per platform.
const STOPS: [(u32, &str); 2] = [(51429, "Northbound"), (51414, "Southbound")];

/// How many departures per direction the display gets (it shows 3, plus missed ones).
const PER_DIRECTION: usize = 6;

/// Both platforms. A platform that can't be fetched (and has nothing recent cached)
/// shows no departures, with `problem` set.
pub async fn board() -> Board {
    let mut board = Board { directions: vec![], alerts: vec![], stale: false, problem: None };
    for (stop, label) in STOPS {
        let departures = match cache::stop(stop).await {
            Some((data, stale)) => {
                board.stale |= stale;
                for alert in &data.alerts {
                    if !board.alerts.contains(alert) {
                        board.alerts.push(alert.clone());
                    }
                }
                data.departures.iter().take(PER_DIRECTION).cloned().collect()
            }
            None => {
                board.problem = Some("Couldn't reach Metro Transit");
                vec![]
            }
        };
        board.directions.push(Direction { label, departures });
    }
    board
}
