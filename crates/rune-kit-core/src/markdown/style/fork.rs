//! The fork's part of [`MarkdownStyle`].

use super::*;

/// What the fork adds to [`MarkdownStyle`].
#[derive(Clone, Debug, Hash)]
pub(in crate::markdown) struct ForkStyle {
    /// GFM alerts' colours: note, tip, important, warning, caution.
    pub(in crate::markdown) alerts: [Color; 5],
}

impl ForkStyle {
    pub(super) fn new(dark: bool) -> Self {
        // GitHub's own.
        let alerts = if dark {
            ["#4493f8", "#3fb950", "#ab7df8", "#d29922", "#f85149"]
        } else {
            ["#0969da", "#1a7f37", "#8250df", "#9a6700", "#cf222e"]
        };
        ForkStyle { alerts: alerts.map(|h| rune::color::hex(h).unwrap_or_default()) }
    }
}

impl MarkdownStyle {
    /// GFM alerts' colours, for their rule, icon and title: note, tip, important, warning,
    /// caution (github.com's by default).
    pub fn alerts(mut self, colors: [Color; 5]) -> Self {
        self.fork.alerts = colors;
        self.invalidate_digest();
        self
    }
}
