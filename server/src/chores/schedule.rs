// Due-date maths. Days are counted in the household's timezone (US Central), so
// "due Saturday" means Saturday at home, not Saturday in UTC.
use super::Repeat;
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;

pub fn local_date(time: DateTime<Utc>, tz: Tz) -> NaiveDate {
    time.with_timezone(&tz).date_naive()
}

/// Midnight at the start of `date` at home, as a UTC time.
pub fn start_of_day(date: NaiveDate, tz: Tz) -> DateTime<Utc> {
    let midnight = date.and_hms_opt(0, 0, 0).expect("midnight is a valid time");
    // `earliest` copes with daylight-saving changes, when a local time can be ambiguous.
    match tz.from_local_datetime(&midnight).earliest() {
        Some(local) => local.with_timezone(&Utc),
        None => Utc.from_utc_datetime(&midnight),
    }
}

/// The first date on or after `date` that falls on `weekday` (0 = Sunday).
pub fn on_or_after(date: NaiveDate, weekday: u8) -> NaiveDate {
    let ahead = (weekday as i64 - date.weekday().num_days_from_sunday() as i64).rem_euclid(7);
    date + Duration::days(ahead)
}

/// When a new weekly chore is first due: the next `weekday`, today included.
pub fn first_weekly(weekday: u8, tz: Tz, now: DateTime<Utc>) -> DateTime<Utc> {
    start_of_day(on_or_after(local_date(now, tz), weekday), tz)
}

/// When the next occurrence is due after finishing one. Keeps the original rhythm
/// (a Saturday chore finished on Thursday comes back next Saturday) and skips any
/// occurrences that have already passed. None for one-time chores.
pub fn next_due(repeat: Repeat, due: DateTime<Utc>, tz: Tz, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    match repeat {
        Repeat::Once => None,
        Repeat::Weekly { weekday } => {
            let today = local_date(now, tz);
            let mut date = on_or_after(local_date(due, tz) + Duration::days(1), weekday);
            while date <= today {
                date += Duration::days(7);
            }
            Some(start_of_day(date, tz))
        }
        Repeat::Hours { every_hours } => {
            let step = Duration::hours(every_hours as i64);
            let mut next = due + step;
            while next <= now {
                next += step;
            }
            Some(next)
        }
    }
}
