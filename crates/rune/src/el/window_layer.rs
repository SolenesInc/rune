//! An element the window owns over every view, as its caption buttons are (`El::window_layer`).

use super::El;
use super::data::ElData;

struct WindowLayer;

impl El {
    /// Marks this element as the window's rather than the view's, as the caption buttons are: an
    /// open modal leaves it and its subtree live to Tab, the pointer and assistive technology.
    /// For a layer an app draws over whatever view shows, such as a notice with an action or
    /// labels for keys, that must stay usable whichever modal is open.
    pub fn window_layer(self) -> Self {
        self.data(WindowLayer)
    }
}

pub(crate) fn holds_window_layer(data: &[ElData]) -> bool {
    data.iter().any(|d| d.is::<WindowLayer>())
}

#[cfg(test)]
#[path = "fork_window_layer_tests.rs"]
mod fork_tests;
