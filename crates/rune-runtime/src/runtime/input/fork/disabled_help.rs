//! A disabled control that is also `El::inert` keeps its tooltips and those inside it: it still
//! says what it is and why it is unavailable, as AppKit's disabled controls do.

use super::*;

impl RuntimeCore {
    /// The pointer may reach node `i`'s tooltip: no modal keeps the pointer from it, and it is
    /// outside any inert subtree or in one whose outermost element is disabled.
    #[doc(hidden)] pub fn help_pointer_allowed(&self, i: usize) -> bool {
        self.pointer_member(i) && !self.inert_without_help(i)
    }

    fn inert_without_help(&self, i: usize) -> bool {
        std::iter::successors(Some(i), |&j| self.tree.node(j).parent())
            .take_while(|&j| self.tree.node(j).inert())
            .last()
            .is_some_and(|outermost| !self.tree.node(outermost).a11y.disabled)
    }
}
