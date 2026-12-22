use std::ops::Range;

use rune_core::tok::TextStyle;

use super::with_text;
use crate::{Alignment, Ink, TextInput};

/// [`layout`](super::layout) of a line that `rich` draws with `El::wrap_anywhere` and
/// `El::no_wrap_ranges`, so its caret and hit tests follow the lines it draws. The ranges must
/// start and end between characters.
pub fn layout_no_wrap(text: &str, spans: &[crate::Span], no_wrap: &[Range<usize>], style: TextStyle, max_width: Option<f32>) -> std::rc::Rc<parley::Layout<Ink>> {
    let no_wrap_ranges: Vec<(u32, u32)> = no_wrap.iter().map(|r| (r.start as u32, r.end as u32)).collect();
    let line = TextInput { no_wrap_ranges: &no_wrap_ranges, wrap_anywhere: true, ..TextInput::plain(text, spans, style) };
    with_text(|t| t.layout_for_spec(&line, 1.0, max_width, Alignment::Start))
}
