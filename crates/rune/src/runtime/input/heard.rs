//! `App::on_input`: the app hears each input the person gives the window, whether or not
//! anything takes it, as a web page's capture-phase listeners on `window` do. `Tx::inputs`
//! counts the inputs that are the person's acts.

use super::*;

/// What an input the window heard was: an act of the person, which `Tx::inputs` counts, or
/// input that only follows one, such as pointer motion, a release or a key's auto-repeat.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Heard {
    Act,
    Following,
}

impl Heard {
    pub(crate) fn of(act: bool) -> Heard {
        if act { Heard::Act } else { Heard::Following }
    }

    /// A physical key's first press is an act, unless the key is a modifier.
    pub(crate) fn physical(event: &crate::PhysicalInput) -> Heard {
        use crate::PhysicalKeyCode as Code;
        Heard::of(matches!(event, crate::PhysicalInput::Key { key, pressed: true, repeat: false, .. }
            if !matches!(key, Code::ShiftLeft | Code::ShiftRight | Code::ControlLeft | Code::ControlRight
                | Code::AltLeft | Code::AltRight | Code::SuperLeft | Code::SuperRight | Code::CapsLock | Code::Fn)))
    }
}

impl RuntimeCore {
    /// Every input entry point calls this as the input arrives, before it queues or runs
    /// anything: an act advances `Tx::inputs`, and the app hears the input at the next
    /// [`Self::tell_heard`].
    #[inline]
    pub(crate) fn heard_input(&mut self, heard: Heard) {
        if heard == Heard::Act { crate::input::acts::act(); }
        self.frame.heard_input = true;
    }

    /// Tells the app's `on_input` hook of the input since the last call. A window calls it
    /// after each event and a `Runtime` after each input it takes, so the hook runs before the
    /// handlers the input queued. What the hook changes marks nothing dirty: it follows the
    /// person, not the view.
    pub(crate) fn tell_heard(&mut self, app: &mut dyn AppDriver) {
        if !std::mem::take(&mut self.frame.heard_input) || !app.has_on_input() { return; }
        let (mut one, stall) = self.begin_update(app);
        app.on_input(&mut one);
        self.finish_update(app, stall, one, false, false);
    }
}

impl<S: 'static> Runtime<S> {
    #[inline]
    pub(in crate::runtime) fn tell_heard(&mut self) {
        let (core, mut app) = self.split_mut();
        core.tell_heard(&mut app);
    }
}
