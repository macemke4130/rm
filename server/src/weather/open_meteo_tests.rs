// Tests for reading Open-Meteo replies (a trimmed copy of a real one for 55406).
use super::open_meteo::parse;

const REPLY: &str = r#"{
  "latitude": 44.94, "longitude": -93.22, "timezone": "America/Chicago",
  "current": { "time": "2026-12-25T17:00", "interval": 900, "temperature_2m": 25.0, "apparent_temperature": 17.4,
    "weather_code": 3, "wind_speed_10m": 4.6, "is_day": 0 },
  "hourly": { "time": ["2026-12-25T17:00", "2026-12-25T18:00"], "temperature_2m": [25.0, 25.6],
    "weather_code": [3, 71], "precipitation_probability": [0, null] },
  "daily": { "time": ["2026-12-25", "2026-12-26"], "temperature_2m_max": [29.0, 31.6], "temperature_2m_min": [4.5, 10.8],
    "weather_code": [45, 73], "precipitation_probability_max": [0, 16],
    "sunrise": ["2026-12-25T07:50", "2026-12-26T07:50"], "sunset": ["2026-12-25T16:37", "2026-12-26T16:38"] }
}"#;

#[test]
fn reads_current_weather() {
    let weather = parse(REPLY).unwrap();
    let now = &weather.current;
    assert_eq!((now.temp, now.feels_like, now.code, now.is_day, now.wind_mph), (25.0, 17.4, 3, false, 4.6));
}

#[test]
fn turns_columns_into_rows() {
    let weather = parse(REPLY).unwrap();
    assert_eq!(weather.hours.len(), 2);
    assert_eq!((weather.hours[1].time.as_str(), weather.hours[1].code, weather.hours[1].rain_chance), ("2026-12-25T18:00", 71, None));
    assert_eq!(weather.days.len(), 2);
    let tomorrow = &weather.days[1];
    assert_eq!((tomorrow.date.as_str(), tomorrow.high, tomorrow.low, tomorrow.rain_chance), ("2026-12-26", 31.6, 10.8, Some(16)));
    assert_eq!((weather.days[0].sunrise.as_deref(), weather.days[0].sunset.as_deref()), (Some("2026-12-25T07:50"), Some("2026-12-25T16:37")));
}
