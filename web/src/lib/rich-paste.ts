// Tidies HTML pasted into a recipe (e.g. copied from a recipe website): keeps headings,
// paragraphs, lists, bold, italic and web links, and drops everything else (styles,
// images, scripts, ads), keeping only the text of what's dropped. The server cleans
// it again before saving (rich_text.rs); this just keeps the editor looking right.

// Tags we keep, and what they become. Headings come in two sizes, like the toolbar's.
const KEEP: Record<string, string> = {
  H1: 'h2', H2: 'h2', H3: 'h3', H4: 'h3', H5: 'h3', H6: 'h3',
  P: 'p', DIV: 'p', BR: 'br', UL: 'ul', OL: 'ol', LI: 'li',
  B: 'b', STRONG: 'b', I: 'i', EM: 'i', A: 'a',
};
// Dropped along with everything inside them.
const SKIP = new Set(['SCRIPT', 'STYLE', 'HEAD', 'TITLE', 'META', 'IMG', 'SVG', 'PICTURE', 'VIDEO', 'IFRAME', 'BUTTON', 'FORM', 'NOSCRIPT', 'TEMPLATE']);

function copy(node: Node, into: Node) {
  for (const child of Array.from(node.childNodes)) {
    if (child.nodeType === Node.TEXT_NODE) {
      into.appendChild(document.createTextNode(child.textContent ?? ''));
    } else if (child instanceof Element && !SKIP.has(child.tagName)) {
      const tag = KEEP[child.tagName];
      const href = child.getAttribute('href') ?? '';
      if (!tag || (tag === 'a' && !/^https?:/i.test(href))) {
        copy(child, into); // unwrap: keep the text, lose the tag
        continue;
      }
      const kept = document.createElement(tag);
      if (tag === 'a') kept.setAttribute('href', href);
      copy(child, kept);
      into.appendChild(kept);
    }
  }
}

export function tidyPastedHtml(html: string): string {
  const parsed = new DOMParser().parseFromString(html, 'text/html'); // never runs scripts
  const box = document.createElement('div');
  copy(parsed.body, box);
  return box.innerHTML;
}
