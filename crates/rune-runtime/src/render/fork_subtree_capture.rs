//! The isolated element capture the runtime hands its host: the paint-level stream, and the video
//! and external surfaces that stream draws.

use super::PaintSurfaceDraw;
use crate::text::FontSmoothing;

/// A [`rune_render_core::SubtreeCapture`] with the surfaces in it, moved to the capture's origin.
/// A CPU painter and a capture in tiles leave the surfaces out.
#[derive(Clone)]
pub struct SubtreeCapture {
    pub stream: rune_render_core::SubtreeCapture<FontSmoothing>,
    pub surfaces: Vec<PaintSurfaceDraw>,
}

impl std::ops::Deref for SubtreeCapture {
    type Target = rune_render_core::SubtreeCapture<FontSmoothing>;

    fn deref(&self) -> &Self::Target {
        &self.stream
    }
}
