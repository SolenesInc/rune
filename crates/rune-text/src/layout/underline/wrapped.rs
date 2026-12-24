//! Where a line's underlines may run: not under the spaces a wrap leaves hanging past its words.

use parley::PositionedLayoutItem;

use super::{line_end, underline_edges_with_end};
use crate::Ink;

/// One line's reach for underlines, found once per line.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct LineReach {
    /// [`line_end`] of the line.
    end: f32,
    /// The layout x an underline may run between: unbounded but where the line's hanging spaces are.
    from: f32,
    to: f32,
}

impl LineReach {
    /// A line that wrapped ends its underlines at its last word, on whichever side its text ends.
    /// One that ends its text, or stands before a newline, keeps the spaces it was given.
    pub fn of(layout: &parley::Layout<Ink>, line: &parley::Line<'_, Ink>) -> Self {
        let end = line_end(line);
        let (mut from, mut to) = (f32::NEG_INFINITY, f32::INFINITY);
        let hanging = line.metrics().hanging_advance;
        if hanging > 0.0 && matches!(line.break_reason(), parley::BreakReason::Regular | parley::BreakReason::Emergency) {
            if layout.is_rtl() {
                let start = line.items().fold(f32::INFINITY, |s, item| match item {
                    PositionedLayoutItem::GlyphRun(gr) => s.min(gr.offset()),
                    PositionedLayoutItem::InlineBox(_) => s,
                });
                from = start + hanging;
            } else {
                to = end - hanging;
            }
        }
        Self { end, from, to }
    }

    /// [`super::underline_edges`] of layout x `a..b`, or `None` when only hanging spaces lie there.
    pub fn edges(&self, origin_x: f32, a: f32, b: f32) -> Option<(f32, f32)> {
        (b > self.from && a < self.to).then(|| underline_edges_with_end(self.end, origin_x, a.max(self.from), b.min(self.to)))
    }
}
