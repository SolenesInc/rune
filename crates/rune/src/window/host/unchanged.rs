//! An `Unchanged` frame builds the picture on screen and takes no drawable, yet it leaves on
//! screen what the runtime built, including the commit that produced it: `App::on_frame_drawn`
//! reads it then too, so an app that tracks which commit the window shows sees an idle window
//! catch up to its last commit instead of waiting for a draw that never comes.

use super::app::WindowApp;
use crate::frame::encoded::FrameReports;
use crate::time::Instant;

/// Reports an `Unchanged` frame and runs the app's `on_frame_drawn` hook on the runtime it shows.
pub(in crate::window) fn report_unchanged(reports: &mut FrameReports, app: &mut dyn WindowApp, presents_at: Option<Instant>) {
    reports.unchanged(presents_at);
    app.inspect_frame();
}

#[cfg(test)]
#[path = "fork_unchanged_tests.rs"]
mod fork_tests;
