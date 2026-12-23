//! The fork's part of [`Markdown`]'s configuration.

use super::*;

/// What the fork adds to [`Markdown`].
#[derive(Clone, Default)]
pub(super) struct ForkWires {
    /// See [`Markdown::details`].
    pub(super) details: Option<quote::DetailsWire>,
}

impl ForkWires {
    /// Whether a document with these draws the same from the same source and style.
    pub(super) fn can_cache(&self) -> bool {
        self.details.is_none()
    }
}
