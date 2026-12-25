//! A modal that opens over another is the one a screen reader reads and Escape closes, whichever
//! elements left the window before it opened.

use rune::{Cx, El, Env, Key, Runtime, Tx, col, el, text};

#[derive(Default)]
struct State {
    rows: usize,
    panel: bool,
    dialog: bool,
}

fn view(state: &State, _: &mut Cx<State>) -> El {
    let modal = |key: &'static str, close: fn(&mut State, &mut Tx)| {
        el().key(key).role("dialog").label(key).absolute(0.0, 0.0).size(200.0, 200.0).modal_tx(true, close).child(text(key))
    };
    col()
        .w_full()
        .h_full()
        .children((0..state.rows).map(|i| el().key(format!("row.{i}")).size(10.0, 1.0)))
        .children(state.panel.then(|| modal("panel", |s, _| s.panel = false)))
        .children(state.dialog.then(|| modal("dialog", |s, _| s.dialog = false)))
}

#[test]
fn a_modal_opened_over_another_is_on_top_when_it_mounts_into_freed_slots() {
    let mut rt = Runtime::new(State { rows: 60, ..State::default() }, view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let mut step = |change: fn(&mut State)| {
        rt.update(move |s, _| change(s));
        rt.frame(1.0);
        rt.frame(1.0);
    };
    step(|s| s.panel = true);
    step(|s| s.rows = 0);
    step(|s| s.dialog = true);
    let tree = rt.accessibility_json().to_string();
    assert!(tree.contains("\"dialog\"") && !tree.contains("\"panel\""), "{tree}");
    rt.key(Key::Escape.into());
    rt.frame(0.0);
    assert!(rt.state.panel && !rt.state.dialog, "Escape closes the dialog on top");
}
