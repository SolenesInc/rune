//! The fork's part of [`Markdown`]'s configuration.

use super::*;

/// What the fork adds to [`Markdown`].
#[derive(Clone, Default)]
pub(super) struct ForkWires {
    /// See [`Markdown::details`].
    pub(super) details: Option<quote::DetailsWire>,
    /// See [`Markdown::on_highlight`].
    pub(super) on_highlight: Option<highlight::press::HighlightWire>,
    /// See [`Markdown::link_mark`].
    pub(super) link_mark: Option<fork_link_mark::LinkMark>,
}

impl ForkWires {
    /// Whether a document with these draws the same from the same source and style.
    pub(super) fn can_cache(&self) -> bool {
        self.details.is_none() && self.on_highlight.is_none() && self.link_mark.is_none()
    }
}
