//! One glyph with macOS font smoothing, for a renderer that keeps its own glyph atlas.
use rune_core::color::Color;
use rune_font::FontRef;
use rune_svg::Placement;

use super::smoothing::{ApplePipeline, Job, Smoothing, color_bucket, radius_for_bucket};

/// How heavily font smoothing dilates glyphs drawn in one colour: CoreText's luminance bucket.
/// Glyphs whose inks share one share their masks, so a renderer with its own glyph atlas keys
/// its glyphs by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SmoothingInk(u8);

impl SmoothingInk {
    pub fn of(color: Color) -> SmoothingInk {
        SmoothingInk(color_bucket(color))
    }
}

/// A glyph's coverage as Rune's own text draws it with font smoothing on, so a terminal's text,
/// say, weighs what Rune's does. `phase_x` is the pen's fraction of a device pixel, `font_data`
/// and `font_index` name the font in its file, and the placement's `top` is rows above the
/// baseline.
pub fn smoothed_glyph(
    font_data: &[u8],
    font_index: u32,
    coords: &[i16],
    glyph: u16,
    ppem: f32,
    phase_x: f32,
    ink: SmoothingInk,
) -> Option<(Vec<u8>, Placement)> {
    let font = FontRef::from_index(font_data, font_index).ok()?;
    let mut smoothing = Smoothing::default();
    smoothing.set_pipeline(ApplePipeline::SMOOTHED);
    let radius = radius_for_bucket(f64::from(ppem), ink.0);
    smoothing.mask(&Job { font: &font, key: (0, 0, 0), coords, glyph, ppem, phase_x, shift_y: 0.0, radius, skew: 0 })
}
