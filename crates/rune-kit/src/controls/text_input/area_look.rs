//! What an app sets on a text area's look: its type, its padding and its placeholder's ink.

use rune::{Color, TextStyle};

use super::TextArea;

impl TextArea {
    /// The text's type, the kit's [`crate::TextAreaMetrics::style`] unless set; rows are its lines.
    pub fn font(mut self, style: TextStyle) -> Self {
        self.font = Some(style);
        self
    }
    /// The space between the box's edge and its text: `x` on the sides, `y` above and below. The
    /// kit's [`crate::TextAreaMetrics::padding`] on every side unless set.
    pub fn padding(mut self, x: f32, y: f32) -> Self {
        self.padding = Some((x, y));
        self
    }
    /// The placeholder's ink, the palette's `text_faint` unless set; an invalid field's stays red.
    pub fn placeholder_ink(mut self, ink: Color) -> Self {
        self.placeholder_ink = Some(ink);
        self
    }
}
