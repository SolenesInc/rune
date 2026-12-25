//! A modal that holds the focus itself because nothing inside it could take it, as while a dialog
//! saves with every button disabled, gives it to a control once one can.
use super::*;

impl RuntimeCore {
    pub(in crate::runtime::input) fn fork_modal_waits_for_a_control(&self, modal: usize) -> bool {
        let n = self.tree.node(modal);
        !self.commit.defaults.web_focus
            && !n.focus.autofocus
            && !self.can_focus(modal)
            && self.kbd.focus.path() == Some(n.path.as_str())
            && self.kbd.pending_focus_step.is_none()
            && self.tab_order_in_modal(modal).into_iter().any(|j| j != modal)
    }
}
