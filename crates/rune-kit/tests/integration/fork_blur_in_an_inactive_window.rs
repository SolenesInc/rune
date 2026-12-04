//! `on_blur` while the window is inactive: the field focused when the window lost focus heard it
//! once, and a field focused after that still hears its own blur, as a window that is driven
//! without being activated (a test harness, or input from assistive technology) moves focus.

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el};
use rune_kit::{Kit, TextInput};

#[derive(Default)]
struct State {
    first: TextEdit,
    second: TextEdit,
    blurred: Vec<(&'static str, String)>,
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Kit::neutral(true);
    col()
        .w_full()
        .h_full()
        .child(
            TextInput::new(&s.first)
                .label("First")
                .on_edit(|s: &mut State| &mut s.first)
                .on_blur(|s: &mut State, _| s.blurred.push(("first", s.first.text.clone())))
                .build(&k)
                .key("first"),
        )
        .child(
            TextInput::new(&s.second)
                .label("Second")
                .on_edit(|s: &mut State| &mut s.second)
                .on_blur(|s: &mut State, _| s.blurred.push(("second", s.second.text.clone())))
                .build(&k)
                .key("second"),
        )
        .child(el().key("other").size(80.0, 24.0).focusable(true))
}

fn runtime() -> Runtime<State> {
    let mut rt = Runtime::new(State::default(), view, (400.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn type_text(rt: &mut Runtime<State>, t: &str) {
    rt.key(KeyEvent { key: Key::Text(t.into()), mods: Mods::default() });
    rt.frame(0.0);
}

fn press(rt: &mut Runtime<State>, key: &str) {
    let at = rt.elements().into_iter().find(|e| e.key.as_deref() == Some(key)).unwrap().rect;
    let (x, y) = (at[0] + at[2] / 2.0, at[1] + at[3] / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
}

#[test]
fn a_field_focused_after_the_window_lost_focus_hears_its_blur() {
    let mut rt = runtime();
    rt.window_focus(false);
    rt.frame(0.0);
    press(&mut rt, "first");
    type_text(&mut rt, "Builder");
    press(&mut rt, "other");
    assert_eq!(rt.state.blurred, [("first", "Builder".to_owned())]);
}

#[test]
fn the_field_the_window_blurred_hears_it_once_and_the_next_field_hears_its_own() {
    let mut rt = runtime();
    press(&mut rt, "first");
    type_text(&mut rt, "a");
    rt.window_focus(false);
    rt.frame(0.0);
    assert_eq!(rt.state.blurred, [("first", "a".to_owned())]);
    press(&mut rt, "second");
    type_text(&mut rt, "b");
    press(&mut rt, "other");
    assert_eq!(rt.state.blurred, [("first", "a".to_owned()), ("second", "b".to_owned())]);
}
