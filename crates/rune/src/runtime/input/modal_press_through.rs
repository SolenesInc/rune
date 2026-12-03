//! `El::modal_press_through`: a press outside a modal that closes on one goes on to what is
//! under it, as a light-dismiss popover's does.

use super::*;

impl crate::El {
    /// A press outside a modal that closes on one ([`El::modal`]'s `click_outside`) goes on to
    /// what is under it after asking the modal to close, as a light-dismiss popover's does: a
    /// press on another control both closes the popover and presses that control, and hover
    /// follows the pointer there. A press on the element the modal is anchored to
    /// ([`El::anchored`]) leaves the modal to that element's press instead, as a popover's
    /// invoker toggles it. Focus and keys stay trapped in the modal. Off by default, when the
    /// press only closes the modal.
    pub fn modal_press_through(mut self, enabled: bool) -> Self {
        if let Some(h) = self.handlers.get_mut_if_some() && let Some(m) = &mut h.modal { m.press_through = enabled; }
        self
    }
}

impl RuntimeCore {
    /// The pointer may reach node `i`: input may (`allowed`), or the open modal lets the
    /// pointer through to what is behind it (`El::modal_press_through`).
    #[inline]
    pub(crate) fn pointer_allowed(&self, i: usize) -> bool {
        self.allowed(i) || (self.modal_presses_through() && !self.tree.nodes.get(i).is_some_and(|n| n.inert))
    }

    /// The open modal closes on an outside press and passes that press through.
    pub(in crate::runtime) fn modal_presses_through(&self) -> bool {
        self.active_modal().is_some_and(|i| self.presses_through(i))
    }

    /// Modal node `i` closes on an outside press and passes that press through.
    fn presses_through(&self, i: usize) -> bool {
        self.tree.nodes.get(i)
            .and_then(|n| n.handlers.modal.as_ref())
            .is_some_and(|m| m.outside && m.dismiss.is_some() && m.press_through)
    }

    /// The modal whose isolation keeps the pointer from `(x, y)`: [`Self::modal_isolating_point`],
    /// unless that modal passes the pointer through to what is behind it.
    pub(in crate::runtime) fn modal_blocking_point(&self, x: f32, y: f32) -> Option<usize> {
        self.modal_isolating_point(x, y).filter(|&i| !self.presses_through(i))
    }

    /// What a primary press on `target`, outside the open modal, does with the modal and the
    /// press: whether it asks the modal to close, and whether the press goes on.
    pub(in crate::runtime) fn outside_press(&self, target: Option<usize>) -> OutsidePress {
        if !self.modal_presses_through() { return OutsidePress { dismiss: true, through: false }; }
        let Some(t) = target else { return OutsidePress { dismiss: true, through: false } };
        OutsidePress { dismiss: !self.on_modal_invoker(t), through: true }
    }

    /// Node `i` is the element the open modal is anchored to, or inside it.
    fn on_modal_invoker(&self, i: usize) -> bool {
        let Some(modal) = self.active_modal().filter(|&m| m < self.tree.nodes.len()) else { return false };
        let anchor = std::iter::successors(Some(modal), |&j| self.tree.nodes[j].parent)
            .find_map(|j| self.tree.nodes[j].above.as_ref());
        let Some(anchor) = anchor else { return false };
        std::iter::successors(Some(i), |&j| self.tree.nodes[j].parent)
            .any(|j| self.tree.nodes[j].key.as_deref() == Some(anchor.key.as_str()))
    }
}

/// `RuntimeCore::outside_press`.
pub(in crate::runtime) struct OutsidePress {
    /// The press asks the modal to close.
    pub dismiss: bool,
    /// The press goes on to the element under it.
    pub through: bool,
}
