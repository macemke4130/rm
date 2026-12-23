// Cleans the ticket's formatted notes. The page sends HTML from a small editor; before
// storing it we keep only harmless formatting, so nothing can inject scripts or styles
// into the other person's page. ammonia is a well-tested library for exactly this.
use std::collections::HashSet;

const MAX_LENGTH: usize = 20_000; // about 15 pages of text; the database limit is 64 KB

pub fn clean(html: Option<String>) -> Result<Option<String>, &'static str> {
    let Some(html) = html else { return Ok(None) };
    if html.len() > MAX_LENGTH {
        return Err("Notes are too long");
    }
    let tags: HashSet<&str> = ["b", "strong", "i", "em", "u", "s", "p", "div", "br", "ul", "ol", "li", "a"].into();
    let cleaned = ammonia::Builder::default()
        .tags(tags)
        .url_schemes(["http", "https", "mailto"].into())
        .link_rel(Some("noopener noreferrer"))
        .clean(&html)
        .to_string();
    // Notes with no actual text (e.g. just "<br>") count as no notes.
    let text = ammonia::Builder::empty().clean(&cleaned).to_string();
    let empty = text.replace("&nbsp;", " ").trim().is_empty();
    Ok(if empty { None } else { Some(cleaned) })
}
