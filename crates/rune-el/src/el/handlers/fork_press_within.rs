//! `El::on_press_within` and `El::keeps_press_from_within`: an element hearing a press on
//! anything inside it.

use crate::el::{El, IntoPressHandler};

impl El {
    /// Runs `handler` when a mouse press of any button lands on this element or on anything it
    /// holds, once the press has moved the focus and before its release, so
    /// [`Tx::focus_within`](crate::Tx::focus_within) with this element's key says whether the
    /// press left the focus inside the element. The press still goes where it was aimed, a handler
    /// of an element holding this one included, so a pane can take the keyboard for a click on any
    /// control inside it, as a DOM `mousedown` listener hears what bubbles up. A press on something
    /// drawn over the element that it doesn't hold, or one a modal keeps from it, doesn't reach it.
    /// The element is the pane of the selectable text inside it: a press on that text goes no
    /// further out than the element, so a drag across the text selects it even when something
    /// holding the element drags.
    pub fn on_press_within<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.handlers.on_press_within = Some(handler.into_tx_handler().0);
        self
    }

    /// A primary press on this element's own surface, not on a control inside it, runs no
    /// [`El::on_press_within`] of the elements holding it, as a DOM `pointerdown` that prevents
    /// its default keeps its `mousedown` from them. A header that drags its pane by its surface
    /// uses it, so starting a drag doesn't select the pane.
    pub fn keeps_press_from_within(mut self) -> Self {
        self.handlers.keeps_press_from_within = true;
        self
    }
}
