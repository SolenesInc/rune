//! A screen reader's request to show an element scrolls every scroll view around it.

use rune::a11y::Action;
use rune::{Cx, El, Env, Runtime, ScrollSpec, col, text};

fn nested(_: &(), _: &mut Cx<()>) -> El {
    let scrolls = || col().scroll(ScrollSpec { stick_bottom: false });
    let inner = scrolls().key("inner").h(60.0).child(col().h(200.0)).child(text("Deep").key("deep").h(20.0));
    scrolls().key("outer").h(200.0).child(col().h(600.0)).child(inner)
}

#[test]
fn a_screen_reader_shows_a_row_through_every_scroll_view_around_it() {
    let mut rt = Runtime::new((), nested, (300.0, 200.0), Env::new(true, 1.0));
    let mut shown = |act: bool| {
        if act {
            assert!(rt.accessibility_action("deep", Action::ScrollIntoView, None));
        }
        for _ in 0..4 {
            rt.frame(0.0);
        }
        rt.elements().into_iter().find(|e| e.key.as_deref() == Some("deep")).expect("the row").visible[3]
    };
    assert_eq!(shown(false), 0.0, "the row starts out of view");
    assert_eq!(shown(true), 20.0, "the whole row shows in the window");
}
