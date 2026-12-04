//! `Cx::focus_leaves_with_its_control`: a focused control that leaves, or is disabled while
//! focused, leaves nothing focused, where Rune otherwise hands focus to its neighbour.
use crate::tok::TextStyle;
use crate::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el};

#[derive(Default)]
struct S {
    leaves: bool,
    field: TextEdit,
    shown: bool,
    disabled: bool,
}

fn view(s: &S, cx: &mut Cx<S>) -> El {
    if s.leaves {
        cx.focus_leaves_with_its_control();
    }
    col()
        .size(300.0, 200.0)
        .children(s.shown.then(|| {
            crate::text_input(&s.field, TextStyle::new(14.0, 400.0))
                .key("field")
                .size(150.0, 30.0)
                .on_edit(|s: &mut S| &mut s.field)
        }))
        .child(
            el().key("go")
                .role("button")
                .label("Go")
                .size(60.0, 24.0)
                .focusable(true)
                .disabled(s.disabled)
                .on_press(|_: &mut S| {}),
        )
        .child(el().key("next").role("button").label("Next").size(60.0, 24.0).focusable(true).on_press(|_: &mut S| {}))
}

fn runtime(leaves: bool) -> Runtime<S> {
    let mut rt = Runtime::new(S { leaves, shown: true, ..S::default() }, view, (300.0, 200.0), Env::new(true, 1.0));
    rt.set_tab_visits_controls(true);
    rt.frame(0.0);
    rt
}

fn settle(rt: &mut Runtime<S>) {
    for _ in 0..60 {
        rt.frame(0.016);
    }
}

fn tab_to(rt: &mut Runtime<S>, key: &str) {
    while focused(rt).as_deref() != Some(key) {
        rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
        rt.frame(0.0);
    }
}

fn focused(rt: &Runtime<S>) -> Option<String> {
    rt.elements().iter().find(|e| e.focused).and_then(|e| e.key.clone())
}

#[test]
fn a_focused_field_that_leaves_after_its_exit_leaves_nothing_focused() {
    for leaves in [false, true] {
        let mut rt = runtime(leaves);
        tab_to(&mut rt, "field");
        rt.update(|s, _| s.shown = false);
        settle(&mut rt);
        let want = if leaves { None } else { Some("go".to_owned()) };
        assert_eq!(focused(&rt), want, "focus_leaves_with_its_control: {leaves}");
    }
}

#[test]
fn a_focused_field_that_leaves_at_once_leaves_nothing_focused() {
    for leaves in [false, true] {
        let mut rt = runtime(leaves);
        tab_to(&mut rt, "field");
        rt.update(|s, tx| {
            tx.instant();
            s.shown = false;
        });
        rt.frame(0.0);
        let want = if leaves { None } else { Some("go".to_owned()) };
        assert_eq!(focused(&rt), want, "focus_leaves_with_its_control: {leaves}");
    }
}

#[test]
fn a_focused_control_disabled_while_focused_leaves_nothing_focused() {
    for leaves in [false, true] {
        let mut rt = runtime(leaves);
        tab_to(&mut rt, "go");
        rt.update(|s, _| s.disabled = true);
        settle(&mut rt);
        let want = if leaves { None } else { Some("next".to_owned()) };
        assert_eq!(focused(&rt), want, "focus_leaves_with_its_control: {leaves}");
    }
}
