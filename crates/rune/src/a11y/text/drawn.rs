//! Text an element draws itself (`El::a11y_text`, `El::a11y_text_from`): read from the app's
//! state by whoever holds it, and published as the element's value and text runs.

use std::cell::Ref;

use accesskit::{Node as AkNode, NodeId as AkId, Role, TextPosition, TextSelection};
use rune_motion::NodeId;

use super::runs::{drawn_lines, position};
use crate::DrawnText;
use crate::a11y::tree::{LINK_BASE, line_id};
use crate::runtime::{HashMap, RuntimeCore};
use crate::states::StatesRef;

/// What each element's own text said when last read from the app's state, by node. Building
/// the tree reads the runtime alone, which has no state, so whoever holds the state reads these
/// first ([`RuntimeCore::a11y_read_own_texts`]); a read only runs when a commit or
/// [`RuntimeCore::a11y_text_changed`] came since the last one.
#[derive(Default)]
pub(crate) struct OwnTexts {
    texts: HashMap<NodeId, DrawnText>,
    /// The commit and change count the texts were read at.
    read_at: Option<(u64, u64)>,
    /// Counts [`RuntimeCore::a11y_text_changed`].
    changes: u64,
    /// Counts reads, for the tree's stamp.
    pub(in crate::a11y) reads: u64,
}

impl RuntimeCore {
    /// Text an [`crate::El::a11y_text_from`] reads changed without the view running again, as a
    /// terminal's screen does: the next accessibility update reads it again.
    pub fn a11y_text_changed(&mut self) {
        let own = self.host.a11y_own.get_mut();
        own.changes = own.changes.wrapping_add(1);
    }

    /// Whether an assistive client listens, so a host reads the elements' own texts for it.
    pub(crate) fn a11y_listening(&self) -> bool { self.host.a11y().is_some() }

    /// Reads each element's own text from `states`, when a commit or
    /// [`Self::a11y_text_changed`] came since the last read.
    pub(crate) fn a11y_read_own_texts(&self, states: StatesRef<'_>) {
        let mut own = self.host.a11y_own.borrow_mut();
        let at = (self.commit.commits, own.changes);
        if own.read_at == Some(at) { return; }
        own.texts = self.tree.nodes.iter().filter_map(|n| {
            let read = n.handlers.get()?.own_text.as_ref()?;
            Some((n.id, read(states)?))
        }).collect();
        own.read_at = Some(at);
        own.reads = own.reads.wrapping_add(1);
    }

    /// The text node `i` draws itself, as last read.
    pub(in crate::a11y) fn a11y_own_text(&self, i: usize) -> Option<Ref<'_, DrawnText>> {
        let id = self.tree.nodes[i].id;
        Ref::filter_map(self.host.a11y_own.borrow(), |own| own.texts.get(&id)).ok()
    }

    /// Node `i`'s own drawn text as text runs without geometry, since the rows are the app's,
    /// with its caret or selection in them.
    pub(super) fn a11y_drawn_runs(&self, i: usize, drawn: &DrawnText, out: &mut Vec<(AkId, AkNode)>) {
        let id = self.tree.nodes[i].id;
        let lines = drawn_lines(&drawn.text, &drawn.wraps);
        if lines.len() > LINK_BASE as usize - 2 { return; }
        let me = out.len() - 1;
        for (k, l) in lines.iter().enumerate() {
            let mut run = AkNode::new(Role::TextRun);
            run.set_value(drawn.text.get(l.range.clone()).unwrap_or(""));
            run.set_character_lengths(l.lengths.clone());
            run.set_word_starts(l.word_starts.clone());
            if l.continues_line && k > 0 { run.set_previous_on_line(line_id(id, k - 1)); }
            if lines.get(k + 1).is_some_and(|next| next.continues_line) { run.set_next_on_line(line_id(id, k + 1)); }
            out[me].1.push_child(line_id(id, k));
            out.push((line_id(id, k), run));
        }
        let at = |byte: usize| position(&lines, byte.min(drawn.text.len())).map(|(k, c)| TextPosition { node: line_id(id, k), character_index: c });
        if let (Some(anchor), Some(focus)) = (at(drawn.anchor), at(drawn.focus)) {
            out[me].1.set_text_selection(TextSelection { anchor, focus });
        }
    }
}
