//! `Runtime::a11y_activate` and `Runtime::a11y_update`: a test listens as a screen reader does and
//! hears the tree, then only what changed.
use rune::{Cx, El, Env, Runtime, col, el};

fn view(label: &String, _: &mut Cx<String>) -> El {
    col().w_full().h_full().child(el().key("save").role("button").label(label.clone()).w(80.0).h(24.0))
}

fn labels(update: &rune::accesskit::TreeUpdate) -> Vec<String> {
    update.nodes.iter().filter_map(|(_, node)| node.label().map(str::to_owned)).collect()
}

#[test]
fn a_listener_hears_the_tree_and_then_what_changed() {
    let mut rt = Runtime::new("Save".to_owned(), view, (200.0, 100.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert!(rt.a11y_update().is_none(), "nothing is sent before a client listens");
    rt.a11y_activate("listener");
    rt.frame(0.0);
    let first = rt.a11y_update().expect("the whole tree once a client listens");
    assert!(labels(&first).iter().any(|l| l == "Save"));
    rt.frame(1.0 / 60.0);
    assert!(rt.a11y_update().is_none(), "an unchanged frame sends nothing");
    rt.state = "Saved".to_owned();
    rt.invalidate();
    rt.frame(1.0 / 60.0);
    let next = rt.a11y_update().expect("a changed label is sent");
    assert!(labels(&next).iter().any(|l| l == "Saved"));
}
