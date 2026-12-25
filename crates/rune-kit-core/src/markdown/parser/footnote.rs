//! Footnotes: `[^label]` marks numbered by their first use, and their definitions listed under a
//! rule at the document's end.

use super::super::*;
use super::builder::{Builder, Container};
use super::{BlockMap, Source};

/// A footnote's definition (`[^label]: text`), with the code sources and list items inside it,
/// which are drawn after the document's own. While it is being read, `sources` and `tasks`
/// instead hold the document's, set aside.
pub(super) struct Footnote {
    label: String,
    blocks: Vec<Block>,
    maps: Vec<BlockMap>,
    sources: Vec<Source>,
    tasks: Vec<Option<(TaskState, usize)>>,
}

/// `n` in superscript digits, a footnote's mark.
fn superscript(n: usize) -> String {
    const DIGITS: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    n.to_string().bytes().map(|d| DIGITS[usize::from(d - b'0')]).collect()
}

impl Builder {
    pub(super) fn footnote_mark(&mut self, label: &str, range: Range<usize>) {
        let n = self.noted.iter().position(|l| l == label).unwrap_or_else(|| {
            self.noted.push(label.to_owned());
            self.noted.len() - 1
        });
        let (_, inl, _, map) = self.inline();
        let start = inl.text.len();
        inl.text.push_str(&superscript(n + 1));
        map.push_raw(range, start..inl.text.len());
    }

    pub(super) fn open_footnote(&mut self, label: &str) {
        self.flush_inline();
        let (sources, tasks) = (std::mem::take(&mut self.sources), std::mem::take(&mut self.tasks));
        let note = Footnote { label: label.to_owned(), blocks: Vec::new(), maps: Vec::new(), sources, tasks };
        self.stack.push((Container::Footnote(Box::new(note)), Vec::new(), Vec::new()));
    }

    pub(super) fn push_footnote(&mut self, mut note: Footnote, blocks: Vec<Block>, maps: Vec<BlockMap>) {
        std::mem::swap(&mut self.sources, &mut note.sources);
        std::mem::swap(&mut self.tasks, &mut note.tasks);
        self.footnotes.push(Footnote { blocks, maps, ..note });
    }

    /// Ends the document's `blocks` with its footnotes, in the order of their first marks; one
    /// nothing refers to comes after those. `end` is the source's length.
    pub(super) fn end_footnotes(&mut self, blocks: &mut Vec<Block>, maps: &mut Vec<BlockMap>, end: usize) {
        if self.footnotes.is_empty() {
            return;
        }
        let mut notes = std::mem::take(&mut self.footnotes);
        notes.sort_by_key(|f| self.noted.iter().position(|l| *l == f.label).unwrap_or(usize::MAX));
        let (mut items, mut item_maps) = (Vec::with_capacity(notes.len()), Vec::with_capacity(notes.len()));
        for f in notes {
            // Every list item has its place among the tasks, as `Tag::Item` gives it one.
            self.tasks.push(None);
            self.tasks.extend(f.tasks);
            self.sources.extend(f.sources);
            items.push(f.blocks);
            item_maps.push(f.maps);
        }
        blocks.extend([Block::Rule, Block::List { start: Some(1), items }]);
        maps.extend([BlockMap::None, BlockMap::List(item_maps)]);
        self.block_starts.extend([end, end]);
    }
}
