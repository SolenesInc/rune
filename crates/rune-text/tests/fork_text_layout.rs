//! An app that draws its own editor lines moves its caret and hit-tests on the layout Rune lays
//! them out with, and one with its own glyph atlas shapes and rasterizes as Rune's text does.
use rune_core::tok::{Family, TextStyle};
use rune_text::{
    Affinity, MeasuredLayout, RichLayoutOptions, SmoothingInk, Span, SpanStyle, advance, layout, layout_styled,
    layout_styled_no_wrap, measure, smoothed_glyph,
};

const DOWN: Affinity = Affinity::Downstream;

fn style() -> TextStyle {
    TextStyle::new(15.0, 400.0).lh(22.0)
}

#[test]
fn fork_a_caret_sits_after_the_text_before_it_and_a_press_there_finds_that_byte() {
    let text = "Hello, world";
    let l = layout(text, &[], style(), None);
    let [x, _, w, h] = l.caret(5, DOWN, 2.0);
    assert!((x - advance("Hello", style())).abs() < 0.5, "{x}");
    assert_eq!((w, h), (2.0, 22.0));
    assert_eq!(l.hit(x + 0.5, 5.0).0, 5);
    assert_eq!(l.hit(10_000.0, 5.0).0, text.len());
}

#[test]
fn fork_a_wrapped_text_moves_by_visual_lines_and_matches_what_measure_says() {
    let text = "amber lantern orchard quiet harbor copper meadow signal drift pebble willow ember";
    let l = layout(text, &[], style(), Some(160.0));
    assert_eq!(l.size().1, measure(text, &[], style(), Some(160.0)).1);
    let lines = l.lines();
    assert!(lines.len() >= 3, "it wraps onto three lines or more: {}", lines.len());

    let (down, side, goal) = l.move_line(2, DOWN, true, None).expect("a line below");
    assert!(lines[1].range.contains(&down), "{down} is on the second line {:?}", lines[1].range);
    assert_eq!(l.move_line(down, side, false, Some(goal)).expect("a line above").0, 2, "Up goes back");
    assert_eq!(l.move_line(2, DOWN, false, None), None, "nothing above the first line");

    let (end, side) = l.line_edge(2, DOWN, true);
    assert_eq!(l.visual_line(end, side), (0, lines.len()), "End stays on its line");
    assert_eq!(l.visual_line(end, DOWN).0, 1, "the same byte also starts the next");
    assert_eq!(l.line_edge(down, DOWN, false).0, lines[1].range.start);

    let boxes = l.range_boxes(0..text.len());
    assert_eq!(boxes.len(), lines.len(), "one box on each line");
    assert!(boxes.is_sorted_by(|a, b| a.0[1] < b.0[1]), "from the first line down: {boxes:?}");
}

#[test]
fn fork_a_caret_moves_by_drawn_words_in_a_right_to_left_text() {
    let latin = layout("one two", &[], style(), None);
    assert!(!latin.is_rtl());
    assert_eq!(latin.move_visually(7, DOWN, false, true).expect("a word to the left").0, 4);
    assert_eq!(latin.move_visually(0, DOWN, false, true), None);
    let arabic = "\u{645}\u{631}\u{62d}\u{628}\u{627} \u{628}\u{643}";
    let l = layout(arabic, &[], style(), None);
    assert!(l.is_rtl());
    let left = l.move_visually(0, DOWN, false, false).expect("text to the left").0;
    assert!(left > 0, "left reads on in a right-to-left text");
}

#[test]
fn fork_a_layout_takes_the_spans_and_families_the_text_draws_with() {
    let text = "iiiiiiii and";
    let x = |l: &MeasuredLayout| l.caret(8, DOWN, 1.0)[0];
    let plain = layout(text, &[], style(), None);
    let big = layout(text, &[Span::new(0, 8).size(30.0)], style(), None);
    assert!(x(&big) > x(&plain) * 1.5, "{} {}", x(&big), x(&plain));
    let mono = [SpanStyle::new(0, 8).family(Family::Mono)];
    let mono = layout_styled(text, &[], &mono, style(), None, RichLayoutOptions::default());
    assert!((x(&mono) - advance("iiiiiiii", style().mono())).abs() < 0.5, "{}", x(&mono));
}

#[test]
fn fork_a_no_wrap_layout_keeps_a_name_whole_on_the_next_line() {
    let text = "run cargo-mutants";
    let name = 4..text.len();
    let width = Some(advance("run cargo-mu", style()));
    assert_eq!(layout(text, &[], style(), width).lines()[1].range.start, 10, "a line may end after a hyphen");
    let whole = layout_styled_no_wrap(text, &[], &[], std::slice::from_ref(&name), style(), width, RichLayoutOptions::default());
    assert_eq!(whole.lines()[1].range, name);
    assert_eq!(whole.hit(0.0, 33.0).0, name.start);
}

/// Shapes one letter and rasterizes it from the run's own font, as a terminal fills its atlas:
/// light ink takes more coverage than dark.
#[test]
fn fork_a_layout_s_glyphs_rasterize_with_their_inks_smoothing() {
    let l = layout("l", &[], style().mono(), None);
    let run = l.glyph_runs().next().expect("one run");
    let glyph = run.glyphs().next().expect("one glyph");
    assert!((glyph.advance - advance("l", style().mono())).abs() < 0.5);
    let coverage = |ink: &str| {
        let ink = SmoothingInk::of(rune_core::color::hex(ink).unwrap());
        let (mask, at) =
            smoothed_glyph(run.font_data(), run.font_index(), run.normalized_coords(), glyph.id as u16, 28.0, 0.0, ink)
                .expect("a drawn glyph");
        assert_eq!(mask.len(), (at.width * at.height) as usize);
        mask.iter().map(|&v| u32::from(v)).sum::<u32>()
    };
    let (dark, light) = (coverage("#000000"), coverage("#ffffff"));
    assert!(0 < dark && dark < light, "dark {dark}, light {light}");
}
