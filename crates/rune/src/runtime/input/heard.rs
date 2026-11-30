//! `App::on_input`: the app hears each input the person gives the window, whether or not
//! anything takes it, as a web page's capture-phase listeners on `window` do.

use super::*;

impl RuntimeCore {
    /// Every input entry point calls this as the input arrives: the app hears it at the next
    /// [`Self::tell_heard`].
    #[inline]
    pub(crate) fn heard_input(&mut self) { self.frame.heard_input = true; }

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
