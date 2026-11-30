//! Tests of the SolenesInc fork's markdown patches (`FORK.md`).

use super::*;
use rune::{Cx, Env, Runtime, col};

#[test]
fn list_items_and_their_markers_and_deep_headings_take_their_own_font_and_colours() {
    let (marker, deep) = (rune::oklch(0.6, 0.2, 260.0), rune::oklch(0.9, 0.0, 0.0));
    let small = TextStyle { size: 11.0, line_height: 14.0, ..Kit::neutral(true).ty.body };
    fn styled(src: &String, _: &mut Cx<String>) -> El {
        let k = Kit::neutral(true);
        let style = MarkdownStyle::from_kit(&k)
            .list_font(TextStyle { size: 11.0, line_height: 14.0, ..k.ty.body })
            .list_marker(rune::oklch(0.6, 0.2, 260.0))
            .deep_heading(rune::oklch(0.9, 0.0, 0.0));
        col().w_full().child(Markdown::new(src.clone()).render(&style))
    }
    let mut rt = Runtime::new("Above.\n\n- One\n- Two\n\n#### Deep\n".to_owned(), styled, (480.0, 800.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let shown = |t: &str| elements.iter().find(|e| e.text.as_deref() == Some(t)).unwrap_or_else(|| panic!("no text {t:?}"));
    assert_eq!(shown("•").text_color, Some(marker));
    assert_eq!(shown("Deep").text_color, Some(deep));
    assert_eq!(shown("One").rect[3], small.line_height);
    assert!(shown("Above.").rect[3] > small.line_height, "a paragraph outside a list keeps the body font");
}

#[test]
fn each_heading_level_takes_its_own_colour() {
    fn styled(src: &String, _: &mut Cx<String>) -> El {
        let style = MarkdownStyle::from_kit(&Kit::neutral(true))
            .heading_text(2, rune::oklch(0.8, 0.0, 0.0))
            .heading_text(3, rune::oklch(0.7, 0.0, 0.0));
        col().w_full().child(Markdown::new(src.clone()).render(&style))
    }
    let mut rt = Runtime::new("# One\n\n## Two\n\n### Three\n\nBody.\n".to_owned(), styled, (480.0, 800.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let ink = |t: &str| elements.iter().find(|e| e.text.as_deref() == Some(t)).unwrap_or_else(|| panic!("no text {t:?}")).text_color;
    assert_eq!(ink("Two"), Some(rune::oklch(0.8, 0.0, 0.0)));
    assert_eq!(ink("Three"), Some(rune::oklch(0.7, 0.0, 0.0)));
    assert_eq!(ink("One"), ink("Body."), "a level left alone keeps the text colour");
}

