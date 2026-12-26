// Weather for the kitchen heads up display, from Open-Meteo (free for non-commercial use,
// no key; 10,000 requests a day, 600 a minute). Our server fetches at most every 10
// minutes (cache.rs; Open-Meteo's current conditions update every 15), and the display
// asks our server. Weather codes are WMO codes; the page turns them into words and emoji.
mod cache;
mod open_meteo;
#[cfg(test)]
mod open_meteo_tests;

pub use cache::weather;
use serde::Serialize;

/// Zip code 55406 (Minneapolis), as coordinates: Open-Meteo works by position.
const LATITUDE: f64 = 44.9384;
const LONGITUDE: f64 = -93.2214;

#[derive(Serialize)]
pub struct Weather {
    pub current: Current,
    /// 17 hours, starting with the current one.
    pub hours: Vec<Hour>,
    /// Today and tomorrow.
    pub days: Vec<Day>,
    /// True when Open-Meteo couldn't be reached and this is the last good reply.
    pub stale: bool,
}

#[derive(Serialize, Clone)]
pub struct Current {
    pub temp: f64, // °F
    pub feels_like: f64,
    pub code: i32,
    pub is_day: bool,
    pub wind_mph: f64,
}

#[derive(Serialize, Clone)]
pub struct Hour {
    pub time: String, // "2026-12-25T18:00", at home
    pub temp: f64,
    pub code: i32,
    pub rain_chance: Option<i32>, // % (any precipitation)
}

#[derive(Serialize, Clone)]
pub struct Day {
    pub date: String, // "2026-12-26"
    pub high: f64,
    pub low: f64,
    pub code: i32,
    pub rain_chance: Option<i32>,
    pub sunrise: Option<String>, // "2026-12-25T07:50", at home
    pub sunset: Option<String>,
}
