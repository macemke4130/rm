// Asks Open-Meteo for the current weather, 17 hours (the display shows every 2nd for 16) and 2 days (tomorrow only matters late
// at night, when the next hours cross midnight; the display uses today's high and low) at our coordinates, in °F
// and mph with times at home, and turns its column-per-field reply into rows.
use super::{Current, Day, Hour, Weather, LATITUDE, LONGITUDE};
use serde::Deserialize;
use std::time::Duration;

#[derive(Deserialize)]
struct Reply {
    current: RawCurrent,
    hourly: RawHourly,
    daily: RawDaily,
}

#[derive(Deserialize)]
struct RawCurrent {
    temperature_2m: f64,
    apparent_temperature: f64,
    weather_code: i32,
    is_day: i32,
    wind_speed_10m: f64,
}

#[derive(Deserialize)]
struct RawHourly {
    time: Vec<String>,
    temperature_2m: Vec<f64>,
    weather_code: Vec<i32>,
    precipitation_probability: Vec<Option<i32>>,
}

#[derive(Deserialize)]
struct RawDaily {
    time: Vec<String>,
    temperature_2m_max: Vec<f64>,
    temperature_2m_min: Vec<f64>,
    weather_code: Vec<i32>,
    precipitation_probability_max: Vec<Option<i32>>,
    sunrise: Vec<String>,
    sunset: Vec<String>,
}

pub async fn fetch() -> Result<Weather, String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={LATITUDE}&longitude={LONGITUDE}\
         &current=temperature_2m,apparent_temperature,weather_code,wind_speed_10m,is_day\
         &hourly=temperature_2m,weather_code,precipitation_probability\
         &daily=temperature_2m_max,temperature_2m_min,weather_code,precipitation_probability_max,sunrise,sunset\
         &temperature_unit=fahrenheit&wind_speed_unit=mph&timezone=America%2FChicago&forecast_days=2&forecast_hours=17"
    );
    let client = reqwest::Client::builder().timeout(Duration::from_secs(8)).build().map_err(|e| e.to_string())?;
    let response = client.get(url).send().await.and_then(|r| r.error_for_status()).map_err(|e| e.to_string())?;
    parse(&response.text().await.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/// Tested in open_meteo_tests.rs. Rows stop at the shortest column, if they differ.
pub fn parse(json: &str) -> serde_json::Result<Weather> {
    let Reply { current: c, hourly: h, daily: d } = serde_json::from_str(json)?;
    let current = Current { temp: c.temperature_2m, feels_like: c.apparent_temperature, code: c.weather_code, is_day: c.is_day == 1, wind_mph: c.wind_speed_10m };
    let hours = (0..h.time.len().min(h.temperature_2m.len()).min(h.weather_code.len()))
        .map(|i| Hour { time: h.time[i].clone(), temp: h.temperature_2m[i], code: h.weather_code[i], rain_chance: h.precipitation_probability.get(i).copied().flatten() })
        .collect();
    let days = (0..d.time.len().min(d.temperature_2m_max.len()).min(d.temperature_2m_min.len()).min(d.weather_code.len()))
        .map(|i| Day { date: d.time[i].clone(), high: d.temperature_2m_max[i], low: d.temperature_2m_min[i], code: d.weather_code[i], rain_chance: d.precipitation_probability_max.get(i).copied().flatten(),
            sunrise: d.sunrise.get(i).cloned(), sunset: d.sunset.get(i).cloned() })
        .collect();
    Ok(Weather { current, hours, days, stale: false })
}
