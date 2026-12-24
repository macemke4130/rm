// Cleans formatted text (HTML) from the page's small editors before it's stored: bike
// ticket notes and recipes. Only harmless formatting is kept, so nothing can inject
// scripts or styles into the other person's page. ammonia is a well-tested library for this.
use std::collections::HashSet;

#[derive(Clone, Copy)]
pub enum Kind {
    /// Bike ticket notes: bold, italic, underline, lists, links.
    Notes,
    /// Recipes: the same, plus two sizes of heading (h2, h3).
    Recipe,
}

impl Kind {
    fn max_length(self) -> usize {
        match self {
            Kind::Notes => 20_000,  // about 15 pages; the column holds 64 KB
            Kind::Recipe => 60_000, // a long recipe pasted from a website
        }
    }
}

pub fn clean(html: Option<String>, kind: Kind) -> Result<Option<String>, &'static str> {
    let Some(html) = html else { return Ok(None) };
    if html.len() > kind.max_length() {
        return Err("That text is too long");
    }
    let mut tags: HashSet<&str> = ["b", "strong", "i", "em", "u", "s", "p", "div", "br", "ul", "ol", "li", "a"].into();
    if let Kind::Recipe = kind {
        tags.extend(["h2", "h3"]);
    }
    let cleaned = ammonia::Builder::default()
        .tags(tags)
        .url_schemes(["http", "https", "mailto"].into())
        .link_rel(Some("noopener noreferrer"))
        .clean(&html)
        .to_string();
    // Text with no actual words (e.g. just "<br>") counts as empty.
    let text = ammonia::Builder::empty().clean(&cleaned).to_string();
    let empty = text.replace("&nbsp;", " ").trim().is_empty();
    Ok(if empty { None } else { Some(cleaned) })
}
