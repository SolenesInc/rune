//! Hyphenated names in inline code stay on one line.

use std::ops::Range;

use rune::El;

use crate::markdown::{Inline, Style};

/// The hyphens inside each `code` range of `text`, each with the character after it, for
/// [`El::no_wrap_ranges`]: a line ends before or after a name such as `cargo-mutants`, not inside
/// it. An app that draws inline code itself keeps its names whole as
/// [`Markdown`](crate::Markdown) does.
pub fn code_hyphens(text: &str, code: impl IntoIterator<Item = Range<usize>>) -> Vec<Range<usize>> {
    let code = code.into_iter().filter_map(|r| Some((r.start, text.get(r)?)));
    code.flat_map(|(start, code)| {
        code.match_indices('-').filter_map(move |(at, _)| {
            let next = code[at + 1..].chars().next().filter(|c| !c.is_whitespace())?;
            Some(start + at..start + at + 1 + next.len_utf8())
        })
    })
    .collect()
}

/// `e`, which draws `inl`, with the names in its code whole. One wider than its line still
/// breaks, now that it has no hyphen to break at.
pub(super) fn whole_names(e: El, inl: &Inline) -> El {
    let code = inl.spans.iter().filter(|s| s.2 == Style::Code).map(|s| s.0 as usize..s.1 as usize);
    let hyphens = code_hyphens(&inl.text, code);
    if hyphens.is_empty() { e } else { e.wrap_anywhere().no_wrap_ranges(hyphens) }
}
