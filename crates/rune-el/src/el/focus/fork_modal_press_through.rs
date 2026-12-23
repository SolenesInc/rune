//! `El::modal_press_through`: a press outside a modal that closes on one goes on to what is
//! under it, as a light-dismiss popover's does.

use crate::el::El;

impl El {
    /// A press outside a modal that closes on one ([`El::modal`]'s `click_outside`) goes on to
    /// what is under it after asking the modal to close, as a light-dismiss popover's does: a
    /// press on another control both closes the popover and presses that control, and hover
    /// follows the pointer there. A press on the element the modal is anchored to
    /// ([`El::anchored`]) leaves the modal to that element's press instead, as a popover's
    /// invoker toggles it. Focus and keys stay trapped in the modal. Off by default, when the
    /// press only closes the modal. Ignored on non-modals.
    pub fn modal_press_through(mut self, enabled: bool) -> Self {
        if let Some(m) = self.modal_mut() { m.press_through = enabled; }
        self
    }
}
