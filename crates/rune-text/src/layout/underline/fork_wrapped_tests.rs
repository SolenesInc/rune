use rune_core::Color;

use crate::{Span, TextStyle, TextSystem};

/// The left and right ends of each line's underline, and the line's text with where it starts and
/// ends, spaces included, for `src` underlined whole.
fn lines(src: &str, width: Option<f32>, dashed: bool) -> Vec<([f32; 2], String, [f32; 2])> {
    let mut ts = TextSystem::default();
    let span = Span::new(0, src.len());
    let spans = [if dashed { span.underline_dashed(Color::BLACK) } else { span.underline(Color::BLACK) }];
    let layout = ts.layout_rich(src, &spans, TextStyle::new(14.0, 400.0), 1.0, width);
    let mut decos = Vec::new();
    ts.decorations(&layout, &spans, 1.0, [0.0, 0.0], &mut decos);
    layout
        .lines()
        .map(|line| {
            let y = (line.metrics().baseline + 2.0).round();
            let ends = decos.iter().filter(|d| d.rect[1] == y).fold([f32::MAX, f32::MIN], |e, d| [e[0].min(d.rect[0]), e[1].max(d.rect[0] + d.rect[2])]);
            let start = line.metrics().inline_min_coord + line.metrics().offset;
            (ends, src[line.text_range()].to_owned(), [start, start + line.metrics().advance])
        })
        .collect()
}

fn width_of(text: &str) -> f32 {
    TextSystem::default().layout_rich(text, &[], TextStyle::new(14.0, 400.0), 1.0, None).full_width()
}

#[test]
fn a_wrapped_lines_underline_stops_before_the_spaces_at_the_break() {
    for dashed in [false, true] {
        let got = lines("seven little words   that wrap over lines", Some(130.0), dashed);
        assert!(got.len() > 1);
        assert!(got[..got.len() - 1].iter().all(|(_, text, _)| text.ends_with(' ')));
        for ([l, r], text, _) in got {
            assert!(l.abs() <= 1.0 && (r - width_of(text.trim_end())).abs() <= 2.0, "{text:?} is underlined over {l}..{r}, dashed {dashed}");
        }
    }
}

#[test]
fn a_wrapped_right_to_left_lines_underline_stops_before_the_spaces_at_the_break() {
    let got = lines("שבע מילים קטנות שנשברות על פני כמה שורות", Some(130.0), false);
    assert!(got.len() > 1);
    for ([l, r], text, [start, end]) in got {
        let space = width_of(&text) - width_of(text.trim_end());
        assert!((r - end).abs() <= 1.0 && (l - (start + space)).abs() <= 1.0, "{text:?} at {start}..{end} is underlined over {l}..{r}");
    }
}

#[test]
fn text_that_does_not_wrap_keeps_the_underline_under_its_last_space() {
    let [([_, r], ..)] = lines("word ", None, false)[..] else { panic!("one line") };
    assert!((r - width_of("word ")).abs() <= 1.0 && r > width_of("word") + 2.0);
}
