//! The fork's menu builders: what an app sets on a menu's separators, rows and footer.

use super::Menu;

impl Menu {
    /// Insets each separator this far inside the rows' edges, in place of reaching past them
    /// to the menu's edges.
    pub fn separator_inset(mut self, inset: f32) -> Self {
        self.separator_inset = Some(inset);
        self
    }
}
