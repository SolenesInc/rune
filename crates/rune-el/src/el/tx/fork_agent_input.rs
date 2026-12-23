//! `Tx::point_in`, `Tx::press_in` and `Tx::drag_in`: the pointer moved, pressed or dragged among
//! the elements inside one element, as an agent drives a part of the window the person is not using.

use crate::Tx;

/// A queued [`Tx::point_in`], [`Tx::press_in`] or [`Tx::drag_in`], in window points.
#[derive(Clone, Debug)]
#[doc(hidden)] pub enum AgentInput {
    Point { within: String, at: [f32; 2] },
    Press { within: String, at: [f32; 2] },
    Drag { within: String, from: [f32; 2], to: [f32; 2] },
}

impl Tx {
    /// Move the pointer to window point `at` with no button down, among `within` (a key or key
    /// path, as [`Cx::layout`](crate::Cx::layout) resolves it) and its descendants only: each of
    /// them under `at` that a pointer move there reaches hears it in `on_pointer_move`, as it
    /// hears the pointer. Elements outside `within` hear nothing and block nothing. The pointer,
    /// hover, keyboard focus and text selection stay as they are, so `on_hover_change` and hover
    /// looks keep following the person's pointer. Runs after this handler, against the last built
    /// frame.
    pub fn point_in(&mut self, within: impl Into<String>, at: [f32; 2]) {
        self.cold_mut().agent_input.push(AgentInput::Point { within: within.into(), at });
    }

    /// Press window point `at` as a primary click there would, among `within` and its descendants
    /// only: the pointer first moves to `at` as [`Tx::point_in`] moves it, then the topmost of
    /// them under `at` with a press or drag handler gets its `on_press`, and a drag handler there
    /// sees a drag that goes down and up in place. A press that reaches no handler only moves.
    pub fn press_in(&mut self, within: impl Into<String>, at: [f32; 2]) {
        self.cold_mut().agent_input.push(AgentInput::Press { within: within.into(), at });
    }

    /// Drag from window point `from` to `to`, as [`Tx::press_in`] presses: the pointer moves to
    /// `from`, the element with a drag handler that a press at `from` reaches gets `on_drag` going
    /// down at `from`, moving to `to` and up at `to`, and `on_pointer_move` hears the move to `to`
    /// with the button down, then once more with it up.
    pub fn drag_in(&mut self, within: impl Into<String>, from: [f32; 2], to: [f32; 2]) {
        self.cold_mut().agent_input.push(AgentInput::Drag { within: within.into(), from, to });
    }
}