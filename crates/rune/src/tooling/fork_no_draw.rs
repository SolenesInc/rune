//! Fork: `--no-draw`, a headless run that steps every frame as a drawn run does (time, script
//! events, handlers, layout, frame reports, `--trace`, trees) and encodes and submits no GPU
//! work, for runs that read only trees. On a software Vulkan driver, drawing is most of a
//! headless run's time; an app's tree tests on such a CI runner read none of the pixels.
//!
//! A draw-free run refuses an output made of pixels, a run that would open a window, and an app
//! or `--desktop` window with a custom compositor, whose render can change the runtime and so
//! what the tree shows.

use super::Args;
use crate::runtime::RuntimeCore;

/// Why a draw-free run refuses an app with a custom compositor.
pub(crate) const COMPOSITOR: &str = "--no-draw: this app draws through a custom compositor (App::compositor), whose render can change the runtime and what the tree shows; drop --no-draw";

/// The rules `--no-draw` adds to `Args::validate`.
pub(super) fn validate(a: &Args) -> Result<(), &'static str> {
    if !a.no_draw {
        return Ok(());
    }
    #[cfg(feature = "hot")]
    if a.snap_on_patch.is_some() {
        return Err("--no-draw draws nothing, so --snap-on-patch has no pixels to write; drop one of them");
    }
    let pixels = [
        (a.snap.is_some(), "--no-draw draws nothing, so --snap has no pixels to write; drop one of them"),
        (a.out.is_some(), "--no-draw draws nothing, so --out has no pixels to write; drop one of them"),
        (a.video.is_some(), "--no-draw draws nothing, so --video has no pixels to write; drop one of them"),
        (a.strip.is_some(), "--no-draw draws nothing, so --strip has no pixels to write; drop one of them"),
        (a.first_pixels, "--no-draw draws nothing, so --first-pixels has no pixels to report; drop one of them"),
    ];
    if let Some((_, refusal)) = pixels.into_iter().find(|(asked, _)| *asked) {
        return Err(refusal);
    }
    if !a.headless() {
        return Err("--no-draw is for headless runs (--tree, --script, --trace or --desktop)");
    }
    Ok(())
}

/// A draw-free frame's render: no GPU work. A frame capture the app asked for is answered with an
/// error, since no frame is drawn to copy, so nothing waits on it.
pub(crate) fn skip_render(rt: &mut RuntimeCore, has_comp: bool) -> bool {
    if has_comp {
        super::args::die(COMPOSITOR);
    }
    for capture in rt.take_frame_captures() {
        let error = crate::CaptureError::Failed("--no-draw draws no frame to capture".into());
        rt.answer_frame_capture(capture.id, Err(error));
    }
    false
}

#[cfg(test)]
#[path = "fork_no_draw_tests.rs"]
mod tests;
