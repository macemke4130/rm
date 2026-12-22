// Tests for schedule.rs. Run with: cargo test -p server
// January 2027: the 9th, 16th and 23rd are Saturdays (weekday 6).
use super::schedule::{first_weekly, next_due, start_of_day};
use super::Repeat;
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::{America::Chicago, Tz};

const HOME: Tz = Chicago;
const SATURDAY: Repeat = Repeat::Weekly { weekday: 6 };

fn day(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    start_of_day(NaiveDate::from_ymd_opt(y, m, d).unwrap(), HOME)
}

fn noon(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    HOME.with_ymd_and_hms(y, m, d, 12, 0, 0).unwrap().with_timezone(&Utc)
}

#[test]
fn midnight_at_home_is_6am_utc_in_winter() {
    assert_eq!(day(2027, 1, 9), Utc.with_ymd_and_hms(2027, 1, 9, 6, 0, 0).unwrap());
}

#[test]
fn weekly_finished_early_keeps_its_day() {
    // Due Saturday the 9th, finished Thursday the 7th: next is Saturday the 16th.
    assert_eq!(next_due(SATURDAY, day(2027, 1, 9), HOME, noon(2027, 1, 7)), Some(day(2027, 1, 16)));
}

#[test]
fn weekly_finished_on_the_day_or_late() {
    assert_eq!(next_due(SATURDAY, day(2027, 1, 9), HOME, noon(2027, 1, 9)), Some(day(2027, 1, 16)));
    assert_eq!(next_due(SATURDAY, day(2027, 1, 9), HOME, noon(2027, 1, 11)), Some(day(2027, 1, 16)));
    // Very late: skips the missed Saturday (16th) and goes to the next one.
    assert_eq!(next_due(SATURDAY, day(2027, 1, 9), HOME, noon(2027, 1, 20)), Some(day(2027, 1, 23)));
}

#[test]
fn weekly_across_daylight_saving_stays_at_midnight() {
    // Clocks go forward on Sunday 14 March 2027.
    assert_eq!(next_due(SATURDAY, day(2027, 3, 13), HOME, noon(2027, 3, 13)), Some(day(2027, 3, 20)));
    assert_eq!(day(2027, 3, 20), Utc.with_ymd_and_hms(2027, 3, 20, 5, 0, 0).unwrap());
}

#[test]
fn hourly_counts_from_the_due_time_and_skips_missed_ones() {
    let every_two_days = Repeat::Hours { every_hours: 48 };
    let due = noon(2027, 1, 9);
    assert_eq!(next_due(every_two_days, due, HOME, noon(2027, 1, 8)), Some(noon(2027, 1, 11)));
    assert_eq!(next_due(every_two_days, due, HOME, noon(2027, 1, 12)), Some(noon(2027, 1, 13)));
}

#[test]
fn one_time_chores_dont_repeat() {
    assert_eq!(next_due(Repeat::Once, day(2027, 1, 9), HOME, noon(2027, 1, 9)), None);
}

#[test]
fn new_weekly_chore_can_be_due_today() {
    assert_eq!(first_weekly(6, HOME, noon(2027, 1, 9)), day(2027, 1, 9));
    assert_eq!(first_weekly(6, HOME, noon(2027, 1, 10)), day(2027, 1, 16));
}
