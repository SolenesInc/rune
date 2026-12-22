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
    /// The width of rules, table rules and code blocks' outlines: 0.5, a hairline, by default; 1
    /// for a web page's `1px` borders.
    pub fn lines(mut self, width: f32) -> Self {
        self.line = crate::markdown::table::pts(width);
        self
    }
    /// Whether the gap under a heading collapses its bottom margin with the next block's top,
    /// the larger winning, as a page without `h2 + * { margin-top: 0 }` spaces it. Off by
    /// default: the heading's bottom margin alone sets the gap.
    pub fn heading_margins_collapse(mut self, on: bool) -> Self {
        self.heading_margins_collapse = on;
        self
    }
    /// Whether a block quote's text is italic, as CSS's `blockquote { font-style: italic }` (off
    /// by default).
    pub fn quote_italic(mut self, on: bool) -> Self {
        self.quote.italic = on;
        self
    }
    /// A checked task checkbox: its fill, outline and mark, for a box that stays a ring with a
    /// check in it rather than filling ([`Self::task_checkbox`] gives the outline the fill).
    pub fn task_checked(mut self, fill: Color, border: Color, mark: Color) -> Self {
        (self.task.fill_on, self.task.border_on, self.task.mark) = (fill, border, mark);
        self
    }
    /// Task checkboxes' outline width (1 by default) and the room from the box to the item's
    /// text (by default the rest of the list's marker column, so the text lines up with other
    /// items').
    pub fn task_ring(mut self, width: f32, gap: f32) -> Self {
        (self.task.ring, self.task.gap) = (width.max(0.0), Some(gap.max(0.0)));
        self
    }
    /// A checked task's text in `text`, struck through, as a page that dims finished tasks
    /// draws it. Lists inside the item keep their own look.
    pub fn task_done(mut self, text: Color) -> Self {
        self.task.done = Some(text);
        self
    }
    /// The room between a [`Self::list_markers_outside`] marker and its item's text, as a
    /// browser leaves it (a space's width by default).
    pub fn list_marker_gap(mut self, points: f32) -> Self {
        self.list_marker_gap = Some(crate::markdown::table::pts(points));
        self
    }
    /// Inline code at `points`, whatever the size of the text around it, as a page that sets
    /// `code { font-size }` in `rem` (by default [`Self::inline_code_font`]'s multiple of it).
    pub fn inline_code_size(mut self, points: f32) -> Self {
        self.inline_code_size = (points.is_finite() && points > 0.0).then_some(points);
        self
    }
    /// Room in points above and below inline code inside its chip, as CSS `code { padding }`
    /// sets it: the chip then runs from the mono font's ascent to its descent and this much
    /// further.
    pub fn inline_code_pad_y(mut self, pad: f32) -> Self {
        self.inline_code_pad_y = (pad.is_finite() && pad >= 0.0).then_some(pad);
        self
    }
    /// Table body cells' text colour (the body text colour by default), as a page that sets
    /// `td { color }` apart from `p`.
    pub fn table_text(mut self, c: Color) -> Self {
        self.table_text = Some(c);
        self
    }

    /// The widest a top-level paragraph, heading, list or quote runs, centered in the column,
    /// as a web page's `max-width` and `margin-inline: auto` on those blocks keep a reading
    /// measure while tables, code, diagrams and rules take the whole column and a picture
    /// narrower than the column sits centered (none by default). A top-level list or quote
    /// starts where the measure starts and runs to the column's end: its lines, code and
    /// diagrams keep the measure, and its pictures and tables run on to the column's end.
    pub fn prose_measure(mut self, points: f32) -> Self {
        self.prose_measure = (points.is_finite() && points > 0.0).then_some(points);
        self
    }

    /// The widest a line runs in a block that keeps [`Self::prose_measure`], from the measure's
    /// start, as a page sets `max-width: 65ch` on text in a column its other blocks fill (the
    /// whole measure by default). Code in a list or a quote keeps the measure. It takes effect
    /// once [`Self::text_width`] is set.
    pub fn prose_lines(mut self, points: f32) -> Self {
        self.prose_lines = (points.is_finite() && points > 0.0).then_some(points);
        self
    }

    /// A code block that scrolls sideways ([`Markdown::scroll_wide`]) gets a scroll bar in
    /// `style` along its bottom edge, as a web page's `pre { overflow-x: auto }` does: an overlay
    /// bar draws over the block's bottom padding, and a classic one (the system showing classic
    /// bars, or an [`ScrollBarStyle::always_visible`](crate::ScrollBarStyle::always_visible) bar) adds its strip
    /// under the padding while the code overflows ([`ScrollBarStyle::room`](crate::ScrollBarStyle::room)).
    /// None by default.
    pub fn code_scroll_bar(mut self, style: crate::ScrollBarStyle) -> Self {
        self.code_bar = Some(style);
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

    pub(in crate::markdown) fn marker_space(&self) -> f32 {
        match self.list_marker_gap {
            _ if !self.list_outside => 0.0,
            Some(gap) => gap,
            None => rune::text::measure("x x", &[], self.body, None).0 - rune::text::measure("xx", &[], self.body, None).0,
        }
    }

    pub(in crate::markdown) fn inline_code_size_in(&self, size: f32) -> f32 {
        self.inline_code_size.unwrap_or(size * self.inline_code_scale)
    }
}
