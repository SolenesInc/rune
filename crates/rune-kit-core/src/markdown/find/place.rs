//! Where each text a [`Markdown`] draws sits in its document, and which text and bytes a
//! selection covers.

use std::ops::Range;

use rune::SelectedText;

use super::{Rendered, Shown};
use crate::markdown::render::{rendered_keys, tab_pads};
use crate::markdown::{Markdown, SpanMap, bidi};

/// One step down a document to a text: a block among its siblings, or the list item or table
/// cell that holds it. A quote's blocks follow its own block, and so do a `<details>` block's,
/// whose first is its summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TextStep {
    Block(usize),
    Item(usize),
    /// A table's header row.
    Head,
    /// A table's body row.
    Row(usize),
    Cell(usize),
}

/// What [`Rendered`] knows of the document that was drawn.
#[derive(Clone, Debug, Default)]
pub(super) struct Document {
    /// The keys of the top-level blocks, when the app sets some.
    names: Vec<String>,
    sources: Vec<Range<usize>>,
}

/// Where a text sits, and how its drawn bytes differ from its visible ones.
#[derive(Clone, Debug, Default)]
pub(super) struct Placed {
    at: Vec<TextStep>,
    /// Drawn bytes the document doesn't have: direction marks, and spaces that pad a tab.
    added: Vec<Range<usize>>,
    /// Bytes that are drawn but come from no source, such as the room around inline code.
    unsourced: Vec<Range<usize>>,
    /// Where each line of a diff starts, and one past its end. Each line draws as its own text.
    lines: Vec<usize>,
}

/// `at` without the bytes of `ranges` before it.
fn without(at: usize, ranges: &[Range<usize>]) -> usize {
    at - ranges.iter().map(|r| r.end.min(at).saturating_sub(r.start)).sum::<usize>()
}

impl Placed {
    /// `font` is the code blocks'.
    pub(super) fn new(at: &[TextStep], text: &str, map: &SpanMap, shown: Shown<'_>, font: rune::TextStyle) -> Self {
        let added = match shown {
            Shown::Inline(inl) => {
                let mut marks: Vec<usize> = bidi::inline_dir_and_units(inl).1.into_iter().flat_map(|r| [r.start, r.end]).collect();
                marks.sort_unstable();
                // Each mark is three bytes.
                marks.into_iter().enumerate().map(|(n, at)| at + 3 * n..at + 3 * n + 3).collect()
            }
            Shown::Alt => Vec::new(),
            Shown::Code | Shown::Diff | Shown::Mermaid => tab_pads(text, font),
        };
        let mut unsourced = Vec::new();
        let mut end = 0;
        for out in map.0.iter().map(|e| e.out()) {
            if out.start > end {
                unsourced.push(end..out.start);
            }
            end = end.max(out.end);
        }
        let lines = if shown == Shown::Diff {
            std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).chain([text.len() + 1]).collect()
        } else {
            Vec::new()
        };
        Placed { at: at.to_vec(), added, unsourced, lines }
    }

    /// The visible bytes under `drawn`, bytes of the drawn text or of its line `line`.
    fn visible(&self, line: Option<usize>, drawn: Range<usize>) -> Option<Range<usize>> {
        let (start, end) = match line.filter(|_| !self.lines.is_empty()) {
            Some(n) => (*self.lines.get(n)?, *self.lines.get(n + 1)? - 1),
            None if self.lines.is_empty() => (0, usize::MAX),
            None => return None,
        };
        // The line's start with the padding of the lines before it.
        let before = self.added.iter().take_while(|r| without(r.start, &self.added) <= start).map(Range::len).sum::<usize>();
        let visible = |at: usize| without(without(start + before + at, &self.added).min(end), &self.unsourced);
        Some(visible(drawn.start)..visible(drawn.end))
    }
}

impl Markdown {
    /// The texts this draws, as [`Rendered::new`] reads them, that also know where they sit:
    /// [`Rendered::text_at`] finds the text and bytes a selected piece covers, and
    /// [`Rendered::source_ranges`] the source of those bytes, which [`Self::highlights`] takes
    /// back. It reads the document as drawing does, with this one's dialect, transform, text
    /// links, block keys and streaming. A [`Self::link_pill`] draws bytes this can't see, so
    /// offsets after one are off.
    ///
    /// ```
    /// # use rune_kit_core::{Markdown, markdown::TextStep};
    /// let drawn = Markdown::new("# Title\n\n- one\n- two").rendered();
    /// assert_eq!(drawn.texts().collect::<Vec<_>>(), ["Title", "one", "two"]);
    /// assert_eq!(drawn.place(2), [TextStep::Block(1), TextStep::Item(1), TextStep::Block(0)]);
    /// ```
    pub fn rendered(&self) -> Rendered {
        let src = self.src.as_str();
        let ((blocks, sources, _, starts, maps), _, _, _, keys) = self.prepare_document(src, false, self.text_links.is_some());
        // The kit's own code font is monospaced, which pads no tab.
        let font = self.style.as_ref().map_or_else(|| rune::TextStyle::new(1.0, 400.0).family(rune::Family::Mono), |s| s.code_block);
        let ends = starts.iter().skip(1).copied().chain([src.len()]);
        Rendered {
            document: Document {
                names: if keys.is_empty() { Vec::new() } else { rendered_keys(blocks.len(), &keys) },
                sources: starts.iter().zip(ends).map(|(&a, b)| a..a + src.get(a..b).map_or(0, |s| s.trim_end().len())).collect(),
            },
            ..Rendered::read(src, &blocks, &sources, &maps, Some(font))
        }
    }
}

impl Rendered {
    /// Where the text at `index` in [`Self::texts`] sits, from its top-level block down. Empty
    /// unless [`Markdown::rendered`] made this.
    pub fn place(&self, index: usize) -> &[TextStep] {
        self.blocks.get(index).map_or(&[], |b| &b.placed.at)
    }

    /// The source bytes of each top-level block, from the start of its first line to the end of
    /// its last, fences and markers included. Empty unless [`Markdown::rendered`] made this.
    pub fn block_sources(&self) -> &[Range<usize>] {
        &self.document.sources
    }

    /// The text that `piece` of a selection is in, by its index in [`Self::texts`], and the
    /// bytes of it that are selected. `root` is the path of the element
    /// [`Markdown::build`](crate::Markdown::build) made, or empty when `piece`'s path is
    /// relative to it, as in [`El::selection_copy`](rune::El::selection_copy). A line of a diff
    /// is bytes of the diff's one text. `None` for a piece outside `root`, for text the document
    /// has no source for, and unless [`Markdown::rendered`] made this.
    pub fn text_at(&self, root: &str, piece: &SelectedText) -> Option<(usize, Range<usize>)> {
        let path = if root.is_empty() { piece.path() } else { piece.path().strip_prefix(root)?.strip_prefix('/')? };
        let (top, rest) = self.top_block(path)?;
        let (mut at, mut line) = (vec![TextStep::Block(top)], None);
        for seg in rest.split('/') {
            let number = |prefix: char| seg.strip_prefix(prefix).and_then(|n| n.parse().ok());
            let in_row = matches!(at.last(), Some(TextStep::Head | TextStep::Row(_)));
            if seg == "th" {
                at.push(TextStep::Head);
            } else if let Some(n) = number('b') {
                at.push(TextStep::Block(n));
            } else if let Some(n) = number('i') {
                at.push(TextStep::Item(n));
            } else if let Some(n) = number('r') {
                at.push(TextStep::Row(n));
            } else if let Some(n) = number('c').filter(|_| in_row) {
                at.push(TextStep::Cell(n));
            } else if let Some(n) = number('l') {
                line = Some(n);
            } else if seg == "deep-tail" {
                // Blocks nested too deep to draw show as pieces of one text.
                return None;
            }
        }
        let index = self.blocks.iter().position(|b| b.placed.at == at)?;
        let block = &self.blocks[index];
        let range = block.placed.visible(line, piece.range())?;
        block.text.get(range.clone())?;
        Some((index, range))
    }

    /// The top-level block `path` is in, and the rest of the path.
    fn top_block<'a>(&self, path: &'a str) -> Option<(usize, &'a str)> {
        let mut path = path.strip_prefix("vblocks/").unwrap_or(path);
        if !self.document.names.is_empty() {
            // The longest key that is the path or its first segments: an app's key may hold a `/`.
            let names = self.document.names.iter().enumerate();
            return names
                .filter_map(|(i, name)| Some((i, name.len(), path.strip_prefix(name.as_str())?)))
                .filter(|(_, _, rest)| rest.is_empty() || rest.starts_with('/'))
                .max_by_key(|(_, len, _)| *len)
                .map(|(i, _, rest)| (i, rest));
        }
        loop {
            let (seg, rest) = path.split_once('/').unwrap_or((path, ""));
            if let Some(i) = seg.strip_prefix('b').and_then(|n| n.parse().ok()) {
                return Some((i, rest));
            }
            // A long document's blocks sit in chunks: `g0/c1/b40`.
            seg.strip_prefix(['g', 'c'])?.parse::<usize>().ok()?;
            path = rest;
        }
    }
}
