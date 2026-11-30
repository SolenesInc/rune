//! The fork's menu builders: what an app sets on a menu's separators, rows and footer.

use super::{Menu, MenuEntry, MenuItem};

impl Menu {
    /// Insets each separator this far inside the rows' edges, in place of reaching past them
    /// to the menu's edges.
    pub fn separator_inset(mut self, inset: f32) -> Self {
        self.separator_inset = Some(inset);
        self
    }
    /// A line of quiet text under the items, set off by a rule: the keys that drive the menu.
    pub fn note(mut self, n: impl Into<String>) -> Self {
        self.entries.push(MenuEntry::Note(n.into()));
        self
    }
}

impl MenuItem {
    /// Quiet text at the row's end that completes its label, such as when a choice ends:
    /// plainer than a [`MenuItem::badge`], so the labels still scan as the list.
    pub fn detail(mut self, d: impl Into<String>) -> Self {
        self.detail = Some(d.into());
        self
    }
}
