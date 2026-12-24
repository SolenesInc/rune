use crate::el::text;
use crate::{Icon, InlineIcon, PillStyle};

const DOT: Icon = Icon { name: "dot", view: 16.0, body: r#"<circle cx="8" cy="8" r="6" fill="currentColor"/>"# };

#[test]
fn icons_before_two_words_that_touch_both_stand_in_either_order() {
    let words = |at: [usize; 2]| {
        let e = at.into_iter().fold(text("ask Heron/Ledger now"), |e, at| e.inline_icon(at, InlineIcon::glyph(&DOT)));
        e.text.as_ref().unwrap().cold.pills.iter().map(|p| (p.start, p.end)).collect::<Vec<_>>()
    };
    assert_eq!(words([4, 10]), [(4, 10), (10, 16)]);
    assert_eq!(words([10, 4]), [(4, 10), (10, 16)]);
    assert_eq!(words([4, 4]), [(4, 16)], "one place holds one icon");
}

#[test]
fn an_icon_over_a_pill_still_draws_nothing() {
    let e = text("ask Heron/Ledger now").pill(10..16, PillStyle::new()).inline_icon(4, InlineIcon::glyph(&DOT));
    assert_eq!(e.text.as_ref().unwrap().cold.pills.len(), 1);
}
