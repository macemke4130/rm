// Tests for cleaning ticket notes: formatting stays, anything risky goes.
use super::notes::clean;

fn cleaned(html: &str) -> Option<String> {
    clean(Some(html.to_string())).unwrap()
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
    assert_eq!(clean(None).unwrap(), None);
}

#[test]
fn rejects_huge_notes() {
    assert!(clean(Some("a".repeat(20_001))).is_err());
}
