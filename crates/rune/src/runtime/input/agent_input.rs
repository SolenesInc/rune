//! Delivers [`Tx::press_in`] and [`Tx::drag_in`] to handlers without the pointer.

use super::*;
use crate::el::AgentInput;

impl RuntimeCore {
    pub(in crate::runtime) fn queue_agent_input(&mut self, input: AgentInput) {
        match input {
            AgentInput::Press { within, at } => {
                let Some(i) = self.agent_target(&within, at) else { return };
                if self.agent_drags(i) {
                    self.queue_agent_drag(i, at, at);
                }
                if self.tree.nodes[i].handlers.on_press.is_some() {
                    let point = self.pointer_event(i, at[0], at[1]);
                    let path = self.tree.nodes[i].path.clone();
                    self.frame.queue.push(Action::Press(path, crate::PointerButton::Primary, false, Some(point)));
                }
            }
            AgentInput::Drag { within, from, to } => {
                if let Some(i) = self.agent_target(&within, from).filter(|&i| self.agent_drags(i)) {
                    self.queue_agent_drag(i, from, to);
                }
            }
        }
    }

    fn agent_target(&self, within: &str, [x, y]: [f32; 2]) -> Option<usize> {
        let scope = self.tree.selects_index(within)?;
        self.hit.find_hit(|id, r| {
            if !self.hit_contains(id, r, x, y) { return None; }
            let i = *self.tree.node_index.get(&id)?;
            let n = &self.tree.nodes[i];
            (self.tree.is_descendant(i, scope)
                && !self.subtree_exiting(i)
                && self.pointer_allowed(i)
                && (n.handlers.on_press.is_some() || self.agent_drags(i)))
            .then_some(i)
        })
    }

    fn agent_drags(&self, i: usize) -> bool {
        let n = &self.tree.nodes[i];
        n.handlers.on_drag.is_some() && n.handlers.app_drag.is_none() && !self.drags_out(n)
    }

    fn queue_agent_drag(&mut self, i: usize, from: [f32; 2], to: [f32; 2]) {
        let down = self.down_drag(i, from[0], from[1], 1);
        let [x, y] = self.to_local(i, to[0], to[1]);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let moved = Drag { phase: Phase::Move, x, y, dx, dy, window: to, screen: self.screen_at(to[0], to[1]), ..down };
        let path = self.tree.nodes[i].path.clone();
        let button = crate::PointerButton::Primary;
        self.frame.queue.push(Action::Drag(path.clone(), down, button));
        if dx != 0.0 || dy != 0.0 {
            self.frame.queue.push(Action::Drag(path.clone(), moved, button));
        }
        self.frame.queue.push(Action::Drag(path, Drag { phase: Phase::Up, ..moved }, button));
    }
}
