use rune::tok;

use super::*;
use crate::canvas::over_color;

fn on_see_through_cards(dark: bool) -> DiagramStyle {
    let mut style = DiagramStyle::neutral(dark);
    style.node_fill = tok::theme(dark).control_track;
    style
}

fn lightness(c: Color) -> f32 {
    c.to_oklab()[0]
}

#[test]
fn fork_bright_class_fill_with_dark_text_reads_on_see_through_cards() {
    let human = parse_style_props("fill:#89b4fa,stroke:#89b4fa,color:#1e1e2e");
    for dark in [true, false] {
        let style = on_see_through_cards(dark);
        let (fill, _border, text) = human.resolve(&style);
        let shown = over_color(fill, style.surface);
        assert!(fill.a > 0.99, "dark={dark} fill is opaque: {fill:?}");
        assert_eq!(
            lightness(shown) < 0.5,
            dark,
            "dark={dark} fill keeps the theme's side: {shown:?}"
        );
        let diff = (lightness(shown) - lightness(text)).abs();
        assert!(
            diff > 0.45,
            "dark={dark} contrast {diff} between {shown:?} and {text:?}"
        );
    }
}

#[test]
fn fork_class_text_colour_is_judged_against_the_shown_card() {
    let only_text = parse_style_props("color:#1e1e2e");
    let style = on_see_through_cards(true);
    let (fill, _border, text) = only_text.resolve(&style);
    let diff = (lightness(over_color(fill, style.surface)) - lightness(text)).abs();
    assert!(diff > 0.45, "contrast {diff} between {fill:?} and {text:?}");
}

#[test]
fn fork_dark_class_fill_with_light_text_keeps_its_text() {
    let part = parse_style_props("fill:#363f5b,stroke:#89b4fa,color:#cdd6f4");
    let style = on_see_through_cards(true);
    let (_fill, _border, text) = part.resolve(&style);
    assert_eq!(text, parse_color_spec("#cdd6f4").unwrap());
}
