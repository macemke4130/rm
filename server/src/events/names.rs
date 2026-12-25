// Joins item names for alerts: "Risa got Milk, Eggs and Bread".

/// "Milk", "Milk and Eggs", "Milk, Eggs and Bread", "Milk, Eggs and 3 more"
pub fn list_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        [first, second, third] => format!("{first}, {second} and {third}"),
        [first, second, rest @ ..] => format!("{first}, {second} and {} more", rest.len()),
    }
}
