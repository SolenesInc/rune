use rune_core::tok::TextStyle;

use super::with_text;
use crate::{Ink, RichLayoutOptions, Span, SpanStyle};

/// [`layout`](super::layout) with per-range [`SpanStyle`] font family and OpenType feature
/// overrides, as [`measure_styled`](super::measure_styled) takes them: the layout of a line that
/// `rich` draws with `El::span_styles`, so its caret and hit tests follow the drawn glyphs.
pub fn layout_styled(text: &str, spans: &[Span], span_styles: &[SpanStyle], style: TextStyle, max_width: Option<f32>) -> std::rc::Rc<parley::Layout<Ink>> {
    with_text(|t| t.layout_rich_styled(text, spans, span_styles, style, 1.0, max_width, RichLayoutOptions::default()))
}
