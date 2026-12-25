// Keeps the last forecast for 10 minutes, so however many screens are open, Open-Meteo
// gets at most one request per 10 minutes. After a failure the last good one is used for
// up to 2 hours (marked stale), and the next try waits the usual 10 minutes.
use super::{open_meteo, Weather};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const FRESH: Duration = Duration::from_secs(10 * 60);
const USABLE: Duration = Duration::from_secs(2 * 60 * 60);

struct Entry {
    tried: Option<Instant>,
    good: Option<(Instant, Arc<Weather>)>,
}

static CACHE: LazyLock<Mutex<Entry>> = LazyLock::new(|| Mutex::new(Entry { tried: None, good: None }));

/// The forecast and whether it's stale; None if nothing usable.
pub async fn weather() -> Option<(Arc<Weather>, bool)> {
    let usable = |good: Option<(Instant, Arc<Weather>)>| good.filter(|(at, _)| at.elapsed() < USABLE);
    let last_good = {
        let mut entry = CACHE.lock().unwrap();
        if entry.tried.is_some_and(|tried| tried.elapsed() < FRESH) {
            return usable(entry.good.clone()).map(|(at, data)| (data, at.elapsed() >= FRESH));
        }
        entry.tried = Some(Instant::now()); // claim this fetch, so others wait for it
        entry.good.clone()
    };
    match open_meteo::fetch().await {
        Ok(data) => {
            let data = Arc::new(data);
            CACHE.lock().unwrap().good = Some((Instant::now(), data.clone()));
            Some((data, false))
        }
        Err(error) => {
            eprintln!("Open-Meteo: {error}");
            usable(last_good).map(|(_, data)| (data, true))
        }
    }
}
