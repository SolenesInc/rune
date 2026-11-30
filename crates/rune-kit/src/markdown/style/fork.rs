//! The fork's markdown builders: what an app sets on lists, headings, quotes, tasks, rules,
//! inline code and tables.

use super::*;

impl MarkdownStyle {
    /// List items' paragraphs and their markers, as a page that sets `li` apart from `p` draws
    /// them (the body font by default).
    pub fn list_font(mut self, f: TextStyle) -> Self {
        self.list_font = Some(f);
        self
    }
    /// List markers' bullets and numbers, as CSS's `::marker { color }` sets them.
    pub fn list_marker(mut self, c: Color) -> Self {
        self.list_marker = Some(c);
        self
    }
    /// Level 4 and deeper headings: [`Self::heading_text`] at level 4.
    pub fn deep_heading(self, c: Color) -> Self {
        self.heading_text(4, c)
    }
    /// The headings of `level` (1 to 4, where 4 is every deeper level too), as a page that
    /// colours `h1`, `h2` and `h3` apart draws them.
    pub fn heading_text(mut self, level: u8, c: Color) -> Self {
        self.heading_text[usize::from(level.clamp(1, 4)) - 1] = Some(c);
        self
    }

    pub(in crate::markdown) fn para_font(&self, lists: u32) -> TextStyle {
        if lists > 0 { self.item_font() } else { self.body }
    }

    pub(in crate::markdown) fn item_font(&self) -> TextStyle {
        self.list_font.unwrap_or(self.body)
    }

    pub(in crate::markdown) fn marker_ink(&self) -> Color {
        self.list_marker.unwrap_or(self.muted)
    }

    pub(in crate::markdown) fn heading_ink(&self, level: u8) -> Color {
        let i = usize::from(level.clamp(1, 4)) - 1;
        self.heading_text[i].or(self.heading_color).unwrap_or(if i == 3 { self.muted } else { self.text })
    }
}
