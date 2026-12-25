//! `<details>` blocks with their `<summary>`, read from the raw HTML blocks a document may
//! use, and the inline `<br>`, a table cell's only line break. Any other tag, and the text of an
//! HTML block, stays out of the document.

use super::super::*;
use super::builder::{Builder, Container, MAX_ELEMENT_DEPTH};
use super::{BlockMap, SpanMap};

/// An HTML block being read: its text, the source byte it starts at and the map between them.
#[derive(Default)]
pub(super) struct HtmlBlock {
    text: String,
    at: usize,
    map: SpanMap,
}

/// The tags in `html`, in order: where each one's `<` is, its lowercased name, whether it
/// closes, its attributes' text, and the text that follows it up to the next tag.
fn tags(html: &str) -> impl Iterator<Item = (usize, String, bool, &str, &str)> {
    html.split('<').skip(1).filter_map(move |piece| {
        let lt = piece.as_ptr().addr() - html.as_ptr().addr() - 1;
        let (tag, after) = piece.split_once('>')?;
        let (closing, tag) = match tag.strip_prefix('/') {
            Some(rest) => (true, rest),
            None => (false, tag),
        };
        let len = tag.bytes().take_while(u8::is_ascii_alphanumeric).count();
        Some((lt, tag[..len].to_ascii_lowercase(), closing, &tag[len..], after))
    })
}

/// Whether inline HTML is a `<br>`.
pub(super) fn is_break(html: &str) -> bool {
    tags(html).next().is_some_and(|(_, name, closing, ..)| name == "br" && !closing)
}

/// Whether a tag's attributes' text has an `open` attribute.
fn says_open(attrs: &str) -> bool {
    attrs
        .split(|c: char| c.is_whitespace() || c == '/')
        .any(|a| a.split('=').next().is_some_and(|name| name.eq_ignore_ascii_case("open")))
}

/// The source bytes `map` gives for `len` bytes of text at `at`, where it maps them one to one.
fn source_of(map: &SpanMap, at: usize, len: usize) -> Option<Range<usize>> {
    let e = map.0.iter().find(|e| e.src_len() == e.out_len() && e.out().start <= at && at + len <= e.out().end)?;
    let start = e.src().start + at - e.out().start;
    Some(start..start + len)
}

/// The text of `pieces`, slices of `html`, with each run of whitespace one space and none at
/// either end, and its map to the source bytes `src` maps `html` from.
fn collapsed(html: &str, pieces: &[&str], src: &SpanMap) -> (String, SpanMap) {
    let (mut text, mut map, mut space) = (String::new(), SpanMap::default(), None);
    for piece in pieces {
        let base = piece.as_ptr().addr() - html.as_ptr().addr();
        for (i, c) in piece.char_indices() {
            if c.is_whitespace() {
                space = space.or((!text.is_empty()).then_some(base + i));
                continue;
            }
            if let Some(at) = space.take() {
                if let Some(s) = source_of(src, at, 1) {
                    map.push(s, text.len()..text.len() + 1);
                }
                text.push(' ');
            }
            if let Some(s) = source_of(src, base + i, c.len_utf8()) {
                map.push(s, text.len()..text.len() + c.len_utf8());
            }
            text.push(c);
        }
    }
    (text, map)
}

impl Builder {
    /// Breaks the line at a `<br>` at source bytes `range`.
    pub(super) fn push_break(&mut self, range: Range<usize>) {
        let inl = self.inline();
        let start = inl.1.text.len();
        inl.1.text.push('\n');
        inl.3.push(range, start..inl.1.text.len());
    }

    /// Reads `html`, a piece of the HTML block being read, from source bytes `range`.
    pub(super) fn push_html(&mut self, html: &str, range: Range<usize>) {
        let block = self.html.get_or_insert_with(|| HtmlBlock { at: range.start, ..HtmlBlock::default() });
        if range.len() == html.len() {
            block.map.push(range, block.text.len()..block.text.len() + html.len());
        }
        block.text.push_str(html);
    }

    /// Ends the HTML block being read, for the `<details>` blocks it opens, names or closes; what
    /// stands between a `<details>` and its `</details>` is Markdown.
    pub(super) fn end_html(&mut self) {
        let Some(HtmlBlock { text: html, at, map }) = self.html.take() else { return };
        let mut summary: Option<Vec<&str>> = None;
        for (lt, name, closing, attrs, after) in tags(&html) {
            match (name.as_str(), closing) {
                ("details", false) => {
                    let len = "<details".len();
                    self.open_details(says_open(attrs), source_of(&map, lt, len).unwrap_or(at + lt..at + lt + len));
                }
                ("details", true) => self.close_details(),
                ("summary", false) => summary = Some(Vec::new()),
                ("summary", true) => {
                    if let Some(pieces) = summary.take() {
                        self.summarize(collapsed(&html, &pieces, &map));
                    }
                    continue;
                }
                _ => {}
            }
            if let Some(pieces) = summary.as_mut() {
                pieces.push(after);
            }
        }
    }

    /// Opens a `<details>` block whose tag is at `tag`.
    fn open_details(&mut self, open: bool, tag: Range<usize>) {
        self.flush_inline();
        if self.depth() + 2 <= MAX_ELEMENT_DEPTH && self.layout_fits(2) {
            self.stack.push((
                Container::Details { open, tag },
                vec![Block::Para(Inline::default())],
                vec![BlockMap::Inline(SpanMap::default())],
            ));
        } else {
            self.merged_details += 1;
        }
    }

    fn summarize(&mut self, (text, map): (String, SpanMap)) {
        if self.merged_details == 0
            && let Some((Container::Details { .. }, blocks, maps)) = self.stack.last_mut()
        {
            blocks[0] = Block::Para(Inline { text, ..Inline::default() });
            maps[0] = BlockMap::Inline(map);
        }
    }

    fn close_details(&mut self) {
        if self.merged_details > 0 {
            self.merged_details -= 1;
        } else if matches!(self.stack.last(), Some((Container::Details { .. }, ..))) {
            self.pop_container();
        }
    }

    /// Closes the `<details>` blocks an ending list item, quote or footnote leaves open in it.
    pub(super) fn close_details_inside(&mut self) {
        while matches!(self.stack.last(), Some((Container::Details { .. }, ..))) {
            self.pop_container();
        }
    }

    /// The finished `<details>` block of `blocks`, whose maps end with its tag's.
    pub(super) fn push_details(&mut self, open: bool, tag: Range<usize>, blocks: Vec<Block>, mut maps: Vec<BlockMap>) {
        let mut tag_map = SpanMap::default();
        tag_map.push_raw(tag.clone(), 0..tag.len());
        maps.push(BlockMap::Code(tag_map));
        self.push(Block::Quote(Quote { kind: QuoteKind::Details { open }, blocks }), BlockMap::Quote(maps));
    }
}
