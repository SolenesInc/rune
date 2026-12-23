//! `El::modal_press_through`: a press outside a modal that closes on one goes on to what is
//! under it, as a light-dismiss popover's does.

use super::*;

impl RuntimeCore {
    /// The pointer may reach node `i`: it is outside any `El::inert` subtree and
    /// [`Self::pointer_member`].
    #[inline]
    #[doc(hidden)] pub fn pointer_allowed(&self, i: usize) -> bool {
        self.pointer_member(i) && self.tree.get_node(i).is_some_and(|n| !n.inert())
    }

    /// No modal keeps the pointer from node `i`: the node is in the open modal's scope
    /// (`modal_member`), or that modal lets the pointer through to what is behind it
    /// (`El::modal_press_through`).
    #[inline]
    #[doc(hidden)] pub fn pointer_member(&self, i: usize) -> bool {
        self.modal_member(i) || self.modal_presses_through()
    }

    /// The open modal closes on an outside press and passes that press through.
    fn modal_presses_through(&self) -> bool {
        self.active_modal().is_some_and(|i| self.presses_through(i))
    }

    /// Modal node `i` closes on an outside press and passes that press through.
    fn presses_through(&self, i: usize) -> bool {
        self.tree.get_node(i)
            .and_then(|n| n.handlers.modal.as_ref())
            .is_some_and(|m| m.outside && m.dismiss.is_some() && m.press_through)
    }

    /// The modal whose isolation keeps the pointer from `(x, y)`: [`Self::modal_isolating_point`],
    /// unless that modal passes the pointer through to what is behind it.
    #[doc(hidden)] pub fn modal_blocking_point(&self, x: f32, y: f32) -> Option<usize> {
        self.modal_isolating_point(x, y).filter(|&i| !self.presses_through(i))
    }

    /// What a primary press on `target`, outside modal `i`, does with the modal and the press:
    /// whether it asks the modal to close, and whether the press goes on.
    pub(in crate::runtime::input) fn outside_press(&self, i: usize, target: Option<usize>) -> OutsidePress {
        match target.filter(|_| self.presses_through(i)) {
            Some(t) => OutsidePress { dismiss: !self.on_modal_invoker(i, t), through: true },
            None => OutsidePress { dismiss: true, through: false },
        }
    }

    /// Node `i` is the element `modal` is anchored to, or inside it.
    fn on_modal_invoker(&self, modal: usize, i: usize) -> bool {
        let anchor = std::iter::successors(Some(modal), |&j| self.tree.node(j).parent())
            .find_map(|j| self.tree.node(j).above.as_ref());
        let Some(anchor) = anchor else { return false };
        std::iter::successors(Some(i), |&j| self.tree.node(j).parent())
            .any(|j| self.tree.node(j).key.as_deref() == Some(&*anchor.key))
    }
}

/// `RuntimeCore::outside_press`.
pub(in crate::runtime::input) struct OutsidePress {
    /// The press asks the modal to close.
    pub(in crate::runtime::input) dismiss: bool,
    /// The press goes on to the element under it.
    pub(in crate::runtime::input) through: bool,
}
