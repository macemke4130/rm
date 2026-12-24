// Tests for cleaning formatted text: formatting stays, anything risky goes.
use super::rich_text::{clean, Kind};

fn cleaned(html: &str) -> Option<String> {
    clean(Some(html.to_string()), Kind::Notes).unwrap()
}

#[test]
fn keeps_simple_formatting() {
    let html = "<p><b>Rear</b> wheel <i>clicks</i></p><ul><li>under load</li></ul>";
    assert_eq!(cleaned(html).as_deref(), Some(html));
}

#[test]
fn removes_scripts_styles_and_event_handlers() {
    let html = r#"<p onclick="steal()" style="color:red">Hi<script>alert(1)</script><img src=x onerror=alert(1)></p>"#;
    assert_eq!(cleaned(html).as_deref(), Some("<p>Hi</p>"));
}

#[test]
fn makes_links_safe() {
    let html = r#"<a href="https://example.com">part</a><a href="javascript:alert(1)">bad</a>"#;
    assert_eq!(
        cleaned(html).as_deref(),
        Some(r#"<a href="https://example.com" rel="noopener noreferrer">part</a><a rel="noopener noreferrer">bad</a>"#)
    );
}

#[test]
fn empty_notes_become_none() {
    assert_eq!(cleaned("<p><br></p>"), None);
    assert_eq!(cleaned("<div>&nbsp;</div>"), None);
    assert_eq!(clean(None, Kind::Notes).unwrap(), None);
}

#[test]
fn rejects_huge_notes() {
    assert!(clean(Some("a".repeat(20_001)), Kind::Notes).is_err());
}

#[test]
fn recipes_keep_headings_but_notes_dont() {
    let html = "<h2>Ingredients</h2><ul><li>2 eggs</li></ul><h1>Big</h1>";
    let recipe = clean(Some(html.to_string()), Kind::Recipe).unwrap();
    assert_eq!(recipe.as_deref(), Some("<h2>Ingredients</h2><ul><li>2 eggs</li></ul>Big"));
    assert_eq!(cleaned(html).as_deref(), Some("Ingredients<ul><li>2 eggs</li></ul>Big"));
}
