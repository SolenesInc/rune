//! Highlights an app can strike through in a [`Markdown`].

use rune::{Cx, El, Env, Runtime, col};
use rune_kit::Kit;
use rune_kit::markdown::{Highlight, Markdown};

const SRC: &str = "Mark this [link](https://x.dev) passage.\n\n```\nlet mark = 1;\n```\n\n| a |\n|---|\n| cell |\n";

fn at(s: &str) -> std::ops::Range<usize> {
    let start = SRC.find(s).unwrap();
    start..start + s.len()
}

#[test]
fn a_struck_highlight_draws_a_line_through_its_words_in_prose_and_in_code() {
    fn view(struck: &bool, _: &mut Cx<bool>) -> El {
        let mark = |on: bool| if on { Highlight::new().strike() } else { Highlight::new() };
        let marks = [(at("passage"), mark(*struck).key("cut")), (at("mark ="), mark(*struck)), (at("cell"), mark(false))];
        col().w_full().child(Markdown::new(SRC).highlights(marks).build(&Kit::neutral(true)))
    }
    let lines = |struck: bool| {
        let mut rt = Runtime::new(struck, view, (480.0, 400.0), Env::new(true, 1.0));
        rt.frame(0.0);
        let thin = |i: &&rune::render::Instance| i.params[1] == rune::render::KIND_RECT && (0.9..=2.5).contains(&i.rect[3]) && i.rect[2] > 12.0;
        let rects: Vec<[f32; 4]> = rt.instances.iter().filter(thin).map(|i| i.rect).collect();
        let on = |shown: &str| {
            let r = rt.elements().into_iter().find(|e| e.text.as_deref() == Some(shown)).unwrap_or_else(|| panic!("no text {shown:?}")).rect;
            rects.iter().filter(|l| l[1] > r[1] && l[1] + l[3] < r[1] + r[3] && l[0] >= r[0] && l[0] + l[2] <= r[0] + r[2]).count()
        };
        ["Mark this link passage.", "let mark = 1;", "cell"].map(on)
    };
    let (plain, struck) = (lines(false), lines(true));
    assert_eq!([0, 1, 2].map(|i| struck[i] - plain[i]), [1, 1, 0], "{plain:?} {struck:?}");
}
