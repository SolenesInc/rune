//! `MarkdownStyle::code_scroll_bar`: a code block that scrolls sideways carries its own bar.

use rune::{Cx, El, Env, Runtime, col};
use rune_kit::{Kit, Markdown, MarkdownStyle};

#[test]
fn each_wide_code_block_scrolls_under_its_own_bar_and_one_that_fits_shows_none() {
    fn two_docs(src: &String, _: &mut Cx<String>) -> El {
        let k = Kit::neutral(true);
        let style = MarkdownStyle::from_kit(&k).code_scroll_bar(rune_kit::ScrollBarStyle::from_kit(&k).always_visible());
        let doc = || Markdown::new(src.clone()).scroll_wide(true).style(style.clone()).build(&k);
        col().w_full().child(doc()).child(doc())
    }
    let line = format!("let wide = [{}];", (0..60).map(|i| i.to_string()).collect::<Vec<_>>().join(", "));
    let src = format!("```rust\n{line}\n```\n\n```rust\nshort();\n```\n");
    let mut rt = Runtime::new(src, two_docs, (480.0, 800.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(1.0 / 60.0);
    let thumbs = |rt: &Runtime<String>| rt.elements().into_iter().filter(|e| e.key.as_deref() == Some("thumb")).map(|e| e.rect).collect::<Vec<_>>();
    let at_rest = thumbs(&rt);
    assert_eq!(at_rest.len(), 4, "a bar on each code block of both documents: {at_rest:?}");
    let [a_wide, a_short, b_wide, b_short] = at_rest[..] else { unreachable!() };
    assert!(a_wide[2] > 0.0 && b_wide[2] > 0.0, "a block wider than the column shows its thumb: {at_rest:?}");
    assert_eq!((a_short[2], b_short[2]), (0.0, 0.0), "a block that fits shows none");
    let code = rt.elements().into_iter().find(|e| e.text.as_deref().is_some_and(|t| t.starts_with("let wide"))).expect("code").rect;
    rt.wheel_xy(240.0, code[1] + 4.0, -200.0, 0.0);
    rt.frame(1.0 / 60.0);
    rt.frame(1.0 / 60.0);
    let scrolled = thumbs(&rt);
    assert!(scrolled[0][0] > a_wide[0], "the scrolled block's thumb travels: {a_wide:?} -> {:?}", scrolled[0]);
    assert_eq!(scrolled[2], b_wide, "the other document's block keeps its own thumb at its start");
}

#[test]
fn a_wide_code_block_adds_a_classic_bars_strip_under_its_padding_and_an_overlay_bar_draws_over_it() {
    fn doc(src: &String, _: &mut Cx<String>) -> El {
        let k = Kit::neutral(true);
        let style = MarkdownStyle::from_kit(&k).code_scroll_bar(rune_kit::ScrollBarStyle::from_kit(&k));
        col().w_full().child(Markdown::new(src.clone()).scroll_wide(true).style(style).build(&k))
    }
    let line = format!("let wide = [{}];", (0..60).map(|i| i.to_string()).collect::<Vec<_>>().join(", "));
    let src = format!("```rust\n{line}\n```\n\n```rust\nshort();\n```\n");
    let heights = |bars: rune::ScrollBars| {
        let mut rt = Runtime::new(src.clone(), doc, (480.0, 800.0), Env::new(true, 1.0));
        rt.set_system_scroll_bars(bars);
        rt.set_system_scroller_overlay(bars != rune::ScrollBars::Always);
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        let blocks: Vec<f32> = rt.elements().into_iter().filter(|e| e.role == "code").map(|e| e.rect[3]).collect();
        let [wide, short] = blocks[..] else { panic!("two code blocks: {blocks:?}") };
        let strip = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("scroll-bar") && e.rect[3] > 0.0).map(|e| e.rect[3]);
        (wide - short, strip)
    };
    let (classic, strip) = heights(rune::ScrollBars::Always);
    assert_eq!(Some(classic), strip, "under classic bars the wide block grows by its bar's strip");
    let (overlay, _) = heights(rune::ScrollBars::WhenScrolling);
    assert_eq!(overlay, 0.0, "an overlay bar draws over the block's padding, which keeps its height");
}
