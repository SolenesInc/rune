use rune::Color;

use crate::DiagramStyle;
use crate::canvas::over_color;

impl DiagramStyle {
    /// A plain node's card as the reader sees it: [`Self::node_fill`] over the diagram's
    /// surface, so a see-through card adapts user colours to the colour that shows.
    pub(crate) fn node_ground(&self) -> Color {
        over_color(self.node_fill, self.surface)
    }

    /// Whether plain node cards read as dark.
    pub(crate) fn dark_ground(&self) -> bool {
        self.node_ground().to_oklab()[0] < 0.5
    }
}
