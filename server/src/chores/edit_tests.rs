// Tests for where an edited chore's due date lands (EditChore::due in edit.rs).
// Saturday 9 and Wednesday 13 January 2027. Run with: cargo test -p server
use super::EditChore;
use crate::chores::{schedule::start_of_day, Repeat};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::{America::Chicago, Tz};

const HOME: Tz = Chicago;

fn date(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
}

fn edit(repeat: Repeat, next_due: NaiveDate) -> EditChore {
    EditChore { chore_name: "Test".into(), notes: None, points: 10, repeat, next_due }
}

fn at(d: u32, hour: u32) -> DateTime<Utc> {
    HOME.with_ymd_and_hms(2027, 1, d, hour, 0, 0).unwrap().with_timezone(&Utc)
}

#[test]
fn unchanged_date_keeps_the_exact_time() {
    let every_two_days = Repeat::Hours { every_hours: 48 };
    assert_eq!(edit(every_two_days, date(9)).due(Some(at(9, 15)), HOME), at(9, 15));
}

#[test]
fn new_date_is_midnight_at_home() {
    let once = Repeat::Once;
    assert_eq!(edit(once, date(13)).due(Some(at(9, 15)), HOME), start_of_day(date(13), HOME));
    assert_eq!(edit(once, date(13)).due(None, HOME), start_of_day(date(13), HOME));
}

#[test]
fn weekly_moves_to_its_weekday_on_or_after_the_date() {
    // A Saturday chore switched to Wednesday (3): first Wednesday on or after the 9th.
    let wednesday = Repeat::Weekly { weekday: 3 };
    assert_eq!(edit(wednesday, date(9)).due(Some(start_of_day(date(9), HOME)), HOME), start_of_day(date(13), HOME));
    // Already on the right weekday: stays put.
    let saturday = Repeat::Weekly { weekday: 6 };
    assert_eq!(edit(saturday, date(9)).due(Some(start_of_day(date(9), HOME)), HOME), start_of_day(date(9), HOME));
}
