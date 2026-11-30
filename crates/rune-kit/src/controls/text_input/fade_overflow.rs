//! A field whose value fades at each side its scroll hides, in place of a hard cut.

use super::TextInput;

impl TextInput {
    /// A value or placeholder longer than the field fades out at each side it runs past, in
    /// place of a hard cut: at rest at its end, and while the caret has scrolled it, at the
    /// start it scrolled past too ([`rune::El::truncate_fade`]).
    pub fn fade_overflow(mut self) -> Self {
        self.fade_overflow = true;
        self
    }
}
