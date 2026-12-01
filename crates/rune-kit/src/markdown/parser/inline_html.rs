//! The inline HTML a document may use, read into its text and styles: `<br>`, `<b>`, `<strong>`,
//! `<i>`, `<em>`, `<code>`, `<kbd>`, `<s>` and `<del>`. Any other tag stays out of the text, as a
//! browser's sanitizer drops it.

use super::super::Style;
use super::builder::{Builder, end_run, open};
use std::ops::Range;

enum Inline {
    Break,
    Open(Style),
    Close(Style),
}

fn read(html: &str) -> Option<Inline> {
    let inner = html.trim().strip_prefix('<')?.strip_suffix('>')?;
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, inner),
    };
    let name: String = inner.chars().take_while(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase();
    let style = match name.as_str() {
        "br" => return (!closing).then_some(Inline::Break),
        "b" | "strong" => Style::Strong,
        "i" | "em" => Style::Em,
        "code" | "kbd" => Style::Code,
        "s" | "del" => Style::Strike,
        _ => return None,
    };
    Some(if closing { Inline::Close(style) } else { Inline::Open(style) })
}

/// Reads inline HTML `html`, at source bytes `range`, into the inline text `b` is building.
pub(super) fn inline(b: &mut Builder, html: &str, range: Range<usize>) {
    match read(html) {
        Some(Inline::Break) => {
            let inl = b.inline();
            let start = inl.1.text.len();
            inl.1.text.push('\n');
            inl.3.push(range, start..inl.1.text.len());
        }
        Some(Inline::Open(style)) => open(b, style, None),
        Some(Inline::Close(style)) => close_run(b, style),
        None => {}
    }
}

/// Ends the innermost open run when it has `style`; an unmatched closing tag ends nothing.
fn close_run(b: &mut Builder, style: Style) {
    let (_, inl, open, _) = b.inline();
    if open.last().is_some_and(|o| o.style == style)
        && let Some(o) = open.pop()
    {
        end_run(inl, o);
    }
}
