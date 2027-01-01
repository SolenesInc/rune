//! Tests for [`El::focus_skips_links`]: a focus asked for by key passes over the links it names.

use rune::{Cx, El, Env, Key, KeyEvent, Link, Mods, Runtime, col, el, text};

#[derive(Default)]
struct State {
    control: bool,
    heading: &'static str,
}

fn linked(key: &str, id: &str) -> El {
    text("Seed s-1").key(key).link(Link::new(5..8, id))
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    col()
        .key("pane")
        .size(200.0, 120.0)
        .focus_skips_links(|id| id.starts_with("id:"))
        .child(col().key("head").child(linked("heading", s.heading)))
        .children(s.control.then(|| el().key("control").size(80.0, 30.0).role("button").focusable(true)))
}

fn shown(control: bool, heading: &'static str) -> Runtime<State> {
    let mut rt = Runtime::new(State { control, heading }, view, (200.0, 120.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt
}

fn focused(rt: &Runtime<State>) -> Option<String> {
    rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
}

fn asked(rt: &mut Runtime<State>, key: &'static str) -> Option<String> {
    rt.update(move |_, tx| tx.focus_when_shown(key, false));
    rt.frame(0.0);
    focused(rt)
}

#[test]
fn a_key_reaches_the_first_control_past_the_links_named() {
    assert_eq!(asked(&mut shown(true, "id:1"), "pane").as_deref(), Some("control"));
    assert_eq!(asked(&mut shown(true, "https://a.b"), "pane").as_deref(), Some("https://a.b"));
}

#[test]
fn a_key_with_only_such_links_waits_for_a_control() {
    let mut rt = shown(false, "id:1");
    assert_eq!(asked(&mut rt, "head"), None);
    assert_eq!(asked(&mut rt, "pane"), None);
    rt.update(|s, _| s.control = true);
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some("control"));
}

#[test]
fn tab_and_a_link_id_still_reach_them() {
    let mut rt = shown(true, "id:1");
    rt.key(KeyEvent { key: Key::Tab, mods: Mods::default() });
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some("id:1"));
    assert_eq!(asked(&mut shown(true, "id:1"), "id:1").as_deref(), Some("id:1"));
}
