//! `AppHandle::inspect`: a tool reads and drives a live window's `Runtime` on the UI thread.

use super::{AppHandle, Shared};
use crate::Runtime;

pub(crate) type Inspection<S> = Box<dyn FnOnce(&mut Runtime<S>) + Send>;

impl<S: 'static> AppHandle<S> {
    /// Runs `f` on the UI thread with the window's runtime, after the updates queued before it,
    /// for a tool that reads a live window (`Runtime::elements`, `accessibility_json`) or
    /// feeds it input (`Runtime::key`, `pointer_down`). Input `f` queues is handled before the
    /// next inspection runs, without waiting for a frame, so a covered or occluded window
    /// handles it too; the window then draws what changed as it would for an update, and an
    /// inspection that only read draws nothing. Desktop windows run it; other hosts drop `f`
    /// unrun.
    pub fn inspect(&self, f: impl FnOnce(&mut Runtime<S>) + Send + 'static) {
        self.shared.inspections.lock().unwrap().push(Box::new(f));
        self.shared.core.wake();
    }
}

impl<S: 'static> Shared<S> {
    /// The queued inspections, in call order.
    pub(crate) fn take_inspections(&self) -> Vec<Inspection<S>> {
        std::mem::take(&mut self.inspections.lock().unwrap())
    }
}

/// Runs one `AppHandle::inspect` on a built view: what changed since the last frame builds
/// first, and the input or changes the inspection made build after it, as a hidden window's
/// queued keys are (`hidden_input`). A covered window builds no view until it shows again, so
/// without this an inspection would read the view from before it was covered. Returns whether
/// the window needs a frame to show it: one that only read a built view asks for none.
pub(crate) fn inspect<S: 'static>(rt: &mut Runtime<S>, f: Inspection<S>) -> bool {
    let behind = rt.stale();
    if behind { rt.hidden_timer_frame(); }
    f(rt);
    let changed = rt.has_pending_input() || rt.stale();
    if changed { rt.hidden_timer_frame(); }
    behind || changed
}

#[cfg(test)]
#[path = "fork_inspect_tests.rs"]
mod fork_tests;
