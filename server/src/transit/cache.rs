// Keeps each stop's last reply for 30 seconds, so however many screens are open, Metro
// Transit gets at most one request per stop per 30 seconds. If a fetch fails, the last
// good reply is used for up to 5 minutes (marked stale), and the next try waits for the
// usual 30 seconds rather than retrying on every request.
use super::nextrip::{self, StopData};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const FRESH: Duration = Duration::from_secs(30);
const USABLE: Duration = Duration::from_secs(5 * 60);

struct Entry {
    tried: Instant,           // last fetch attempt
    good: Option<(Instant, Arc<StopData>)>, // last successful reply
}

static CACHE: LazyLock<Mutex<HashMap<u32, Entry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// The stop's data and whether it's stale; None if nothing usable.
pub async fn stop(stop: u32) -> Option<(Arc<StopData>, bool)> {
    let last_good = {
        let mut cache = CACHE.lock().unwrap();
        let entry = cache.entry(stop).or_insert(Entry { tried: Instant::now() - FRESH, good: None });
        if entry.tried.elapsed() < FRESH {
            // Tried recently: use what we have (fresh, or stale after a failure).
            return entry.good.as_ref().filter(|(at, _)| at.elapsed() < USABLE).map(|(at, data)| (data.clone(), at.elapsed() >= FRESH));
        }
        entry.tried = Instant::now(); // claim this fetch, so others wait for it
        entry.good.clone()
    };
    match nextrip::fetch(stop).await {
        Ok(data) => {
            let data = Arc::new(data);
            CACHE.lock().unwrap().entry(stop).and_modify(|entry| entry.good = Some((Instant::now(), data.clone())));
            Some((data, false))
        }
        Err(error) => {
            eprintln!("NexTrip stop {stop}: {error}");
            last_good.filter(|(at, _)| at.elapsed() < USABLE).map(|(_, data)| (data, true))
        }
    }
}
