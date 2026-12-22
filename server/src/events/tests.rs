// Tests for joining item names in "Risa got Milk, Eggs and Bread".
use super::list_names;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

#[test]
fn joins_names_readably() {
    assert_eq!(list_names(&names(&["Milk"])), "Milk");
    assert_eq!(list_names(&names(&["Milk", "Eggs"])), "Milk and Eggs");
    assert_eq!(list_names(&names(&["Milk", "Eggs", "Bread"])), "Milk, Eggs and Bread");
    assert_eq!(list_names(&names(&["Milk", "Eggs", "Bread", "Jam", "Tea"])), "Milk, Eggs and 3 more");
}
