//! The fork's hooks into block rendering: italic quotes and finished tasks.

use super::super::*;
use super::{Flow, Renderer};

impl Renderer {
    pub(in crate::markdown) fn flow_font(&self, style: TextStyle) -> TextStyle {
        TextStyle { italic: style.italic || self.flow.get().italic, ..style }
    }

    pub(in crate::markdown) fn flow_strike(&self, e: El, len: usize) -> El {
        if self.flow.get().struck { e.strike(0, len, None) } else { e }
    }

    /// The blocks of a list item about to be drawn: a checked task's in the style's done colour
    /// and struck through, when the style sets one; any other item's not struck.
    pub(in crate::markdown) fn item_done(&self, task: Option<(TaskState, usize)>) {
        let flow = self.flow.get();
        self.flow.set(match self.s.task.done.filter(|_| matches!(task, Some((TaskState::Done, _)))) {
            Some(done) => Flow { ink: Some(done), struck: true, ..flow },
            None => Flow { struck: false, ..flow },
        });
    }
}
