//! Which elements hear a press within them (`El::on_press_within`).

use super::*;

impl RuntimeCore {
    /// Queues `on_press_within` for each element holding the topmost hit at (x, y), innermost
    /// first, up to a node the pointer may not reach. A primary press on an element that keeps
    /// its press from them (`El::keeps_press_from_within`) queues none.
    pub(in crate::runtime) fn queue_presses_within(&mut self, x: f32, y: f32, button: crate::PointerButton) {
        let top = self.hit.top_hit(|id, r| self.hit_contains(id, r, x, y)).and_then(|id| self.tree.node_index.get(&id).copied());
        let kept = |i: usize| self.tree.nodes[i].handlers.get().is_some_and(|h| h.keeps_press_from_within);
        if button == crate::PointerButton::Primary && top.is_some_and(kept) { return; }
        let within: Vec<String> = std::iter::successors(top, |&i| self.tree.nodes[i].parent)
            .take_while(|&i| !self.subtree_exiting(i) && self.pointer_allowed(i))
            .filter(|&i| self.tree.nodes[i].handlers.get().is_some_and(|h| h.on_press_within.is_some()))
            .map(|i| self.tree.nodes[i].path.clone())
            .collect();
        for path in within { self.frame.queue.push(Action::PressWithin(path)); }
    }
}
