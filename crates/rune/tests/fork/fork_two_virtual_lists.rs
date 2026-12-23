//! A virtual list that appears above another takes slots after it: a frame that only repaints
//! still keeps each list's own paint, which debug builds check against the tree.

use rune::{Color, Cx, El, Env, GrowthSpec, Runtime, ScrollSpec, col, el};

struct State {
    above: bool,
}

fn list(key: &str) -> El {
    col()
        .key(key.to_owned())
        .h(100.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("rows")
                .growth(GrowthSpec::default())
                .virtualize(20.0)
                .children((0..12).map(|n| el().key(format!("{n}")).h(20.0).w(80.0))),
        )
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    col()
        .children(s.above.then(|| list("above")))
        .child(list("below"))
        .child(
            el().key("button")
                .size(40.0, 20.0)
                .hover(Color::srgb(0x282828))
                .on_press(|_: &mut State| ()),
        )
        .children((0..200).map(|n| el().key(format!("rule-{n}")).size(80.0, 1.0)))
}

#[test]
fn a_repaint_keeps_the_paint_of_a_list_below_one_that_came_later() {
    let mut rt = Runtime::new(State { above: false }, view, (300.0, 1200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|s, _| s.above = true);
    for _ in 0..4 {
        rt.frame(0.016);
    }
    let (x, y) = rt.find("button").expect("the button shows");
    for (x, y) in [(x, y), (200.0, 1000.0)] {
        rt.pointer_move(x, y);
        for _ in 0..8 {
            rt.frame(0.016);
        }
    }
    assert!(rt.find("above").is_some() && rt.find("below").is_some());
}
