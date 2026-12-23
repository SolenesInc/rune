//! Fork (FORK.md): `Tx::keep_on_screen` holds its element's place in the window when the
//! viewport's own top moves, as when a banner arrives above it.
use super::keeps::Keep;
use super::*;

impl Keep {
    /// Where the element's top holds, from its viewport's top, while that top shows at `top` in
    /// the window at `scale`: where it showed, or the viewport's top when it now starts below that.
    pub(super) fn held_at(&self, top: f32, scale: f32) -> f32 {
        let Some(viewport_was) = self.on_screen else { return self.was };
        let held = self.was + (viewport_was - top) / scale;
        if self.was >= 0.0 { held.max(0.0) } else { held }
    }
}

impl RuntimeCore {
    /// Where node `s`'s top showed in the window on the last frame.
    pub(super) fn screen_top(&self, s: usize) -> f32 {
        self.spatial_offset_xywh(s, self.paint.drawn[s])[1]
    }
}
