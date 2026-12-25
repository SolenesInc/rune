//! The layout behind a measurement, for an app that draws its own editor lines: its caret, presses
//! and selection follow the glyphs the text draws.
use std::ops::Range;
use std::rc::Rc;

use rune_core::tok::TextStyle;

use super::widths::{MeasuredLineMetrics, line_metrics_of};
use super::with_text;
use crate::layout::cursor::{Cursor, line_edge_with_affinity, move_line_strict, range_boxes, visual_step};
use crate::{Affinity, Alignment, BrokenParagraph, GlyphRunView, RichLayoutOptions, Span, SpanStyle, TextFlow, TextInput};

/// One text laid out in points, from [`layout`], [`layout_styled`] or [`layout_no_wrap`].
/// Positions are UTF-8 bytes; at a soft wrap, `Affinity::Upstream` is the end of the line above
/// and `Affinity::Downstream` the start of the line below. Rectangles are `[x, y, w, h]`.
#[derive(Clone)]
pub struct MeasuredLayout {
    paragraph: Rc<BrokenParagraph>,
    text: Box<str>,
}

/// Lays `text` out as [`measure`](super::measure) measures it.
pub fn layout(text: &str, spans: &[Span], style: TextStyle, max_width: Option<f32>) -> MeasuredLayout {
    layout_styled(text, spans, &[], style, max_width, RichLayoutOptions::default())
}

/// [`layout`] with the `El::span_styles` and options the text draws with, as
/// [`measure_styled`](super::measure_styled) takes them.
pub fn layout_styled(
    text: &str,
    spans: &[Span],
    span_styles: &[SpanStyle],
    style: TextStyle,
    max_width: Option<f32>,
    options: RichLayoutOptions,
) -> MeasuredLayout {
    let paragraph = with_text(|t| t.layout_rich_styled(text, spans, span_styles, style, 1.0, max_width, options));
    MeasuredLayout { paragraph, text: text.into() }
}

/// [`layout`] of a line that `rich` draws with `El::wrap_anywhere` and `El::no_wrap_ranges`. The
/// ranges must start and end between characters.
pub fn layout_no_wrap(
    text: &str,
    spans: &[Span],
    no_wrap: &[Range<usize>],
    style: TextStyle,
    max_width: Option<f32>,
) -> MeasuredLayout {
    let no_wrap_ranges: Vec<(u32, u32)> = no_wrap.iter().map(|r| (r.start as u32, r.end as u32)).collect();
    let line = TextInput { no_wrap_ranges: &no_wrap_ranges, wrap_anywhere: true, ..TextInput::plain(text, spans, style) };
    let paragraph = with_text(|t| t.layout_for_spec(&line, 1.0, max_width, Alignment::Start));
    MeasuredLayout { paragraph, text: text.into() }
}

impl MeasuredLayout {
    /// The width of the widest line and the height of them all.
    pub fn size(&self) -> (f32, f32) {
        (self.paragraph.width(), self.paragraph.height())
    }

    /// Whether the paragraph reads right to left.
    pub fn is_rtl(&self) -> bool {
        self.paragraph.is_rtl()
    }

    /// Its visual lines, top to bottom.
    pub fn lines(&self) -> Vec<MeasuredLineMetrics> {
        line_metrics_of(&self.paragraph, self.text.as_bytes())
    }

    /// The caret at `byte`, `width` wide and as tall as its line.
    pub fn caret(&self, byte: usize, affinity: Affinity, width: f32) -> [f32; 4] {
        let b = Cursor::from_byte_index(&self.paragraph, byte, affinity).geometry(&self.paragraph, width);
        [b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0]
    }

    /// The caret a press at `x`, `y` puts down; outside the text, the nearest.
    pub fn hit(&self, x: f32, y: f32) -> (usize, Affinity) {
        let at = Cursor::from_point(&self.paragraph, x, y);
        (at.index(), at.affinity())
    }

    /// The start, or the `end`, of the visual line that holds the caret, as Home and End go.
    pub fn line_edge(&self, byte: usize, affinity: Affinity, end: bool) -> (usize, Affinity) {
        line_edge_with_affinity(&self.paragraph, byte, affinity, end)
    }

    /// The caret one visual line up, or `down`, at `goal_x` or else the caret's own x, with the x
    /// it aimed for. `None` past the first or last line.
    pub fn move_line(&self, byte: usize, affinity: Affinity, down: bool, goal_x: Option<f32>) -> Option<(usize, Affinity, f32)> {
        move_line_strict(&self.paragraph, byte, affinity, down, goal_x)
    }

    /// The caret one character, or one `word`, to the `right` or left as drawn on its visual
    /// line. `None` past that line's edge.
    pub fn move_visually(&self, byte: usize, affinity: Affinity, right: bool, word: bool) -> Option<(usize, Affinity)> {
        visual_step(&self.paragraph, byte, affinity, right, word)
    }

    /// Which visual line holds the caret, and how many there are.
    pub fn visual_line(&self, byte: usize, affinity: Affinity) -> (usize, usize) {
        TextFlow::Single(&self.paragraph).visual_line(byte, affinity)
    }

    /// The boxes that cover `range`, as a selection paints it, each with its visual line.
    pub fn range_boxes(&self, range: Range<usize>) -> Vec<([f32; 4], usize)> {
        let boxes = range_boxes(&self.paragraph, range.start, range.end, true);
        boxes.into_iter().map(|(b, line)| ([b.x0, b.y0, b.x1 - b.x0, b.y1 - b.y0], line)).collect()
    }

    /// The shaped glyphs and their fonts, line by line, for a renderer with its own glyph atlas.
    pub fn glyph_runs(&self) -> impl Iterator<Item = GlyphRunView<'_>> {
        self.paragraph.lines().flat_map(|line| line.glyph_runs())
    }
}
