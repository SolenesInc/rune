//! How a kit frames a standard menu, lays out its rows and draws their labels.

use rune::{Color, TextStyle};

/// How a standard [`crate::Menu`] is framed and its rows laid out when a kit sets one in
/// [`crate::Kit::standard_menu`]. It fills with `c.surface_menu`; its inset is
/// [`crate::MenuMetrics::standard_padding`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandardMenu {
    /// The edge: `c.std_border` at this opacity.
    pub edge_alpha: f32,
    pub radius: f32,
    /// A row's padding, across and down.
    pub row_padding: (f32, f32),
    pub row_radius: f32,
}

/// How a standard menu draws its items' labels when a kit sets one in
/// [`crate::Kit::standard_menu_label`]: an app whose menus list choices in a quieter face than the
/// kit's. `focused_ink` is the label's ink on the row the keys or pointer reach.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuLabel {
    pub font: TextStyle,
    pub ink: Color,
    pub focused_ink: Color,
}
