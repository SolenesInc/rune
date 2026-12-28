//! An Option dead key (`Key::Dead`): handlers hear it before the input method composes it.
use rune::tok::TextStyle;
use rune::{Chord, Cx, El, Env, Ime, Key, KeyEvent, Mods, PhysicalInput, PhysicalKeyCode, Runtime, TextEdit, Tx, col};

#[derive(Default)]
struct S {
    field: TextEdit,
    bound: bool,
    opened: bool,
}

fn view(s: &S, _: &mut Cx<S>) -> El {
    let field = rune::text_input(&s.field, TextStyle::new(14.0, 400.0)).key("field").w(150.0).on_edit(|s: &mut S| &mut s.field);
    col().size(300.0, 100.0).child(field)
}

fn on_key(s: &mut S, ev: &KeyEvent, tx: &mut Tx) -> bool {
    let hit = s.bound && Chord::parse("alt+e").unwrap().matches_tx(ev, tx);
    s.opened |= hit;
    hit
}

fn focused_field(bound: bool) -> Runtime<S> {
    let mut rt = Runtime::new(S { bound, ..S::default() }, view, (300.0, 100.0), Env::default());
    rt.on_key = Some(on_key);
    rt.frame(0.0);
    let (x, y) = rt.find("field").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let _synced_by_the_window = std::mem::take(&mut rt.core_mut().edit.ime_reset);
    rt
}

fn option() -> Mods { Mods { alt: true, ..Mods::default() } }

fn composing() -> Ime { Ime::Preedit("´".into(), Some((0, 2)), Vec::new()) }

#[test]
fn fork_an_option_dead_key_runs_the_shortcut_on_its_key_and_types_nothing() {
    let mut rt = focused_field(true);
    rt.physical_key_input(
        PhysicalInput::Key { key: PhysicalKeyCode::KeyE, mods: option(), pressed: true, repeat: false, text: None, consumed_mods: Mods::default() },
        KeyEvent { key: Key::Dead('´'), mods: option() },
        Some('e'),
    );
    rt.frame(0.0);
    assert!(rt.state.opened, "⌥E's dead key ran the alt+e binding");
    assert!(rt.state.field.text.is_empty(), "the accent did not type into the field");
}

#[test]
fn fork_a_dead_key_that_opens_a_composition_runs_its_shortcut_first_and_drops_the_accent() {
    let mut rt = focused_field(true);
    rt.dead_key(KeyEvent { key: Key::Dead('´'), mods: option() }, PhysicalKeyCode::KeyE, Some('e'), composing());
    rt.frame(0.0);
    assert!(rt.state.opened, "the binding heard the press the input method composed");
    assert!(rt.state.field.preedit().is_none() && rt.state.field.text.is_empty(), "the field shows no accent");
    assert!(rt.core().edit.ime_reset, "the input method is told to drop its accent");
}

#[test]
fn fork_a_dead_key_no_handler_takes_composes_and_then_types_the_accented_letter() {
    let mut rt = focused_field(false);
    rt.dead_key(KeyEvent { key: Key::Dead('´'), mods: option() }, PhysicalKeyCode::KeyE, Some('e'), composing());
    rt.frame(0.0);
    assert_eq!(rt.state.field.preedit().map(|(s, _)| s), Some("´"), "the field shows the accent composing");
    assert!(!rt.core().edit.ime_reset);
    rt.ime(Ime::Commit("é".into()));
    rt.frame(0.0);
    assert_eq!(rt.state.field.text, "é");
}
