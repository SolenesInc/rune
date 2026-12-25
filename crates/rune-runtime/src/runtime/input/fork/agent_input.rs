//! Delivers [`Tx::point_in`], [`Tx::press_in`] and [`Tx::drag_in`] to handlers without the pointer.

use super::*;
use crate::el::tx::fork_agent_input::{AgentInput, TaggedInput};

impl RuntimeCore {
    #[doc(hidden)] pub fn queue_agent_input(&mut self, TaggedInput { tag, input }: TaggedInput) {
        let _tag = rune_core::fork_input_tag::scope(tag);
        match input {
            AgentInput::Point { within, at } => self.queue_agent_move(&within, at, false),
            AgentInput::Press { within, at } => {
                self.queue_agent_move(&within, at, false);
                let Some(i) = self.agent_target(&within, at) else { return };
                if self.agent_drags(i) {
                    self.queue_agent_drag(i, at, at);
                }
                if self.tree.node(i).handlers.on_press.is_some() {
                    let point = self.pointer_event(i, at[0], at[1]);
                    let path = self.tree.node(i).path.to_string();
                    self.frame.queue.push(Action::Press(path, crate::PointerButton::Primary, false, Some(point), 1));
                }
            }
            AgentInput::Drag { within, from, to } => {
                self.queue_agent_move(&within, from, false);
                let target = self.agent_target(&within, from).filter(|&i| self.agent_drags(i));
                let down = target.map(|i| self.queue_agent_drag_down(i, from));
                self.queue_agent_move(&within, to, true);
                if let (Some(i), Some(down)) = (target, down) {
                    self.queue_agent_drag_rest(i, down, from, to);
                }
                self.queue_agent_move(&within, to, false);
            }
        }
    }

    /// Queues `on_pointer_move` for what a pointer move to (x, y) reaches inside `within`: the
    /// topmost element there and each ancestor of it inside `within` that has the handler.
    fn queue_agent_move(&mut self, within: &str, [x, y]: [f32; 2], pressing: bool) {
        let Some(scope) = self.tree.selects_index(within) else { return };
        let top = self.hit.find_hit(|id, r| {
            if !self.hit_contains(id, r, x, y) { return None; }
            let i = self.tree.slot_of_id(id)?;
            (self.tree.is_descendant(i, scope) && !self.subtree_exiting(i) && self.pointer_allowed(i)).then_some(i)
        });
        let Some(top) = top else { return };
        let heard: Vec<usize> = self.hit.hits().iter()
            .filter_map(|&(id, r)| {
                let i = self.tree.slot_of_id(id)?;
                (self.hit_contains(id, r, x, y)
                    && self.tree.is_descendant(i, scope)
                    && self.pointer_allowed(i)
                    && self.tree.node(i).handlers.get().is_some_and(|h| h.on_pointer_move.is_some())
                    && self.node_holds(i, top))
                .then_some(i)
            })
            .collect();
        for i in heard {
            let mut point = self.pointer_event(i, x, y);
            point.pressing = pressing;
            self.frame.queue.push(Action::PointerMove(self.tree.node(i).path.clone(), point));
        }
    }

    fn agent_target(&self, within: &str, [x, y]: [f32; 2]) -> Option<usize> {
        let scope = self.tree.selects_index(within)?;
        self.hit.find_hit(|id, r| {
            if !self.hit_contains(id, r, x, y) { return None; }
            let i = self.tree.slot_of_id(id)?;
            let n = &self.tree.node(i);
            (self.tree.is_descendant(i, scope)
                && !self.subtree_exiting(i)
                && self.pointer_allowed(i)
                && (n.handlers.on_press.is_some() || self.agent_drags(i)))
            .then_some(i)
        })
    }

    fn agent_drags(&self, i: usize) -> bool {
        let n = &self.tree.node(i);
        n.handlers.on_drag.is_some() && n.handlers.app_drag.is_none() && !self.drags_out(n)
    }

    fn queue_agent_drag(&mut self, i: usize, from: [f32; 2], to: [f32; 2]) {
        let down = self.queue_agent_drag_down(i, from);
        self.queue_agent_drag_rest(i, down, from, to);
    }

    fn queue_agent_drag_down(&mut self, i: usize, from: [f32; 2]) -> Drag {
        let down = self.down_drag(i, from[0], from[1], 1, false);
        let path = self.tree.node(i).path.clone();
        self.frame.queue.push(Action::Drag(path, down, crate::PointerButton::Primary));
        down
    }

    fn queue_agent_drag_rest(&mut self, i: usize, down: Drag, from: [f32; 2], to: [f32; 2]) {
        let [x, y] = self.to_local(i, to[0], to[1]);
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let moved = Drag { phase: Phase::Move, x, y, dx, dy, window: to, screen: self.screen_at(to[0], to[1]), ..down };
        let path = self.tree.node(i).path.clone();
        let button = crate::PointerButton::Primary;
        if dx != 0.0 || dy != 0.0 {
            self.frame.queue.push(Action::Drag(path.clone(), moved, button));
        }
        self.frame.queue.push(Action::Drag(path, Drag { phase: Phase::Up, ..moved }, button));
    }
}