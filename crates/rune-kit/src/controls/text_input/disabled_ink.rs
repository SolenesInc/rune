//! A disabled field that shows it is disabled by its value's ink, at full strength.

use rune::Color;

use super::{TextArea, TextInput};

impl TextInput {
    /// The value's ink while the field is disabled. With it the field is not dimmed to half: it
    /// draws at full strength and this ink alone shows it can't be used, so the caller sets
    /// the disabled look apart from the placeholder's.
    pub fn disabled_ink(mut self, ink: Color) -> Self {
        self.disabled_ink = Some(ink);
        self
    }
}

impl TextArea {
    /// The value's ink while the area is disabled, as [`TextInput::disabled_ink`].
    pub fn disabled_ink(mut self, ink: Color) -> Self {
        self.disabled_ink = Some(ink);
        self
    }
}
