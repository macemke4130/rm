// Input checks shared by adding and editing chores. The limits match the database
// columns (chore_name VARCHAR(64), notes VARCHAR(1000), SMALLINT numbers).
use super::Repeat;

pub fn check_fields(name: &str, points: i16, notes: &Option<String>) -> Result<(), &'static str> {
    let name = name.trim().chars().count();
    if name == 0 || name > 64 {
        return Err("Chore name must be 1 to 64 characters");
    }
    if !(1..=999).contains(&points) {
        return Err("Points must be between 1 and 999");
    }
    if notes.as_ref().is_some_and(|notes| notes.chars().count() > 1000) {
        return Err("Notes must be 1000 characters or fewer");
    }
    Ok(())
}

pub fn check_repeat(repeat: Repeat) -> Result<(), &'static str> {
    match repeat {
        Repeat::Weekly { weekday } if weekday > 6 => Err("Weekday must be 0 (Sunday) to 6"),
        Repeat::Hours { every_hours } if every_hours == 0 || every_hours > 8760 => {
            Err("Repeat interval must be 1 hour to 1 year")
        }
        _ => Ok(()),
    }
}
