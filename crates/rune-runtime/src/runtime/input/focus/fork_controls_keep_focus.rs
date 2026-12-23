//! `Cx::controls_keep_focus`: a press on a control leaves focus where it was.

use super::*;

impl RuntimeCore {
    /// A press on `n` leaves focus where it was under [`crate::Cx::controls_keep_focus`].
    #[doc(hidden)] pub fn control_keeps_focus(&self, n: &Node) -> bool {
        self.commit.defaults.controls_keep_focus
            && n.focus.key.is_none()
            && n.focus.physical.is_none()
            && n.handlers.on_press.is_some()
            && PRESSABLE_ROLES.binary_search(&n.role()).is_ok()
    }
}
