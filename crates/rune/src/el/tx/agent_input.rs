//! `Tx::press_in` and `Tx::drag_in`: a press or drag given to the elements inside one element,
//! as an agent drives a part of the window the person is not using.

use crate::Tx;

/// A queued [`Tx::press_in`] or [`Tx::drag_in`], in window points.
#[derive(Clone, Debug)]
pub(crate) enum AgentInput {
    Press { within: String, at: [f32; 2] },
    Drag { within: String, from: [f32; 2], to: [f32; 2] },
}

impl Tx {
    /// Press window point `at` as a primary click there would, among `within` (a key or key
    /// path, as [`Cx::layout`](crate::Cx::layout) resolves it) and its descendants only: the
    /// topmost of them under `at` with a press or drag handler gets its `on_press`, and a drag
    /// handler there sees a drag that goes down and up in place. Elements outside `within`
    /// neither take the press nor block it. The pointer, hover, keyboard focus and text
    /// selection stay as they are. A press that reaches no handler does nothing. Runs after this
    /// handler, against the last built frame.
    pub fn press_in(&mut self, within: impl Into<String>, at: [f32; 2]) {
        self.cold_mut().agent_input.push(AgentInput::Press { within: within.into(), at });
    }

    /// Drag from window point `from` to `to`, as [`Tx::press_in`] presses: the element with a
    /// drag handler that a press at `from` reaches gets `on_drag` going down at `from`, moving to
    /// `to`, and up at `to`.
    pub fn drag_in(&mut self, within: impl Into<String>, from: [f32; 2], to: [f32; 2]) {
        self.cold_mut().agent_input.push(AgentInput::Drag { within: within.into(), from, to });
    }
}
