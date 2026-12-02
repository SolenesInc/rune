//! A frame's requests are collected in a `Tx` built from the runtime, so a pick read's
//! callback (`Tx::element_at`) that runs with it reads the frame's clock, held modifiers, focus
//! and trace, as its handler did: a deadline it stamps from `tx.clock()` is still ahead.

use super::*;

impl RuntimeCore {
    /// The `Tx` a frame collects its requests in, after the clock moved: the runtime's, with
    /// the requests `pending` holds since the last frame.
    pub(in crate::runtime) fn frame_tx(&self, app: &dyn ViewDriver, pending: Tx) -> Tx {
        let polled_change = pending.polled_change;
        let mut tx = self.transaction(app);
        crate::runtime::input::action::merge(&mut tx, pending);
        tx.polled_change = polled_change;
        tx
    }
}
