//! A bar that draws in a strip its viewport keeps clear while the content overflows.

use super::{ScrollBarStyle, show_overlay, style::Track};

impl ScrollBarStyle {
    /// The bar draws in a strip the viewport keeps clear for it while its content overflows,
    /// whenever the bar isn't an overlay: as a browser's classic scroll bar, or a page's styled
    /// `::-webkit-scrollbar`, takes its width from an `overflow: auto` box
    /// ([`rune::El::scroll_room`]). An [`Self::always_visible`] bar takes it whenever the content
    /// overflows; one that follows the system takes it while the system shows classic bars, and
    /// overlays the content's edge while it overlays them.
    pub fn room(mut self) -> Self {
        self.track.gutter = false;
        self.track.room = true;
        self
    }
}

impl Track {
    /// Whether the viewport keeps room for the bar: a [`ScrollBarStyle::room`] bar that is no
    /// overlay.
    pub(super) fn takes_room(&self) -> bool {
        self.room && !show_overlay(self.show)
    }
}

/// `viewport` keeping the strip of the bars that take room.
pub(super) fn keep_room(viewport: rune::El, bars: &[ScrollBarStyle]) -> rune::El {
    let strip = bars.iter().filter(|s| s.track.takes_room()).map(ScrollBarStyle::strip).reduce(f32::max);
    match strip {
        Some(strip) => viewport.scroll_room(strip),
        None => viewport,
    }
}
