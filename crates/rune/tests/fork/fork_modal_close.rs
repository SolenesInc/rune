//! What holds the focus after a modal closes.
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, Tx, col, el};

#[derive(Default)]
struct State { open: bool }
fn button(key: &str) -> El { el().key(key).size(30.0, 30.0).focusable(true).role("button") }
fn key(rt: &mut Runtime<State>, key: Key, shift: bool) {
    rt.key(KeyEvent { key, mods: Mods { shift, ..Default::default() } }); rt.frame(0.0);
}
fn focused<S: 'static>(rt: &Runtime<S>) -> String {
    rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key).unwrap()
}
fn press<S: 'static>(rt: &mut Runtime<S>, key: Key) {
    rt.key(KeyEvent { key, mods: Mods::default() }); rt.frame(0.0);
}

#[test]
fn fork_closing_a_modal_keeps_a_blur_its_press_asked_for_and_otherwise_returns_to_the_opener() {
    fn view(s: &State, _: &mut Cx<State>) -> El {
        col().key("root").size(300.0, 300.0)
            .child(button("opener").on_press(|s: &mut State| s.open = true))
            .children(s.open.then(|| col().key("sheet").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |s: &mut State| s.open = false)
                .child(button("away").on_press(|s: &mut State, tx: &mut Tx| { s.open = false; tx.blur(); }))
                .child(button("close").on_press(|s: &mut State| s.open = false))))
    }
    for (control, after) in [("away", None), ("close", Some("opener"))] {
        let mut rt = Runtime::new(State::default(), view, (300.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        key(&mut rt, Key::Tab, false);
        assert_eq!(focused(&rt), "opener");
        key(&mut rt, Key::Text(" ".into()), false);
        assert!(rt.state.open);
        while focused(&rt) != control { key(&mut rt, Key::Tab, false); }
        key(&mut rt, Key::Text(" ".into()), false);
        assert!(!rt.state.open);
        let now = rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key);
        assert_eq!(now.as_deref(), after, "{control} closes the modal");
    }
}

#[test]
fn fork_a_dialog_whose_buttons_were_all_disabled_focuses_one_once_it_can() {
    #[derive(Default)]
    struct Dialog { saving: bool }
    fn view(s: &Dialog, _: &mut Cx<Dialog>) -> El {
        col().key("root").size(300.0, 300.0)
            .child(col().key("sheet").role("dialog").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |_: &mut Dialog| ())
                .child(button("deny").disabled(s.saving).on_press(|s: &mut Dialog| s.saving = true)))
    }
    let mut rt = Runtime::new(Dialog::default(), view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(focused(&rt), "deny");
    press(&mut rt, Key::Text(" ".into()));
    assert!(rt.state.saving);
    rt.update(|s, _| s.saving = false);
    rt.frame(0.0);
    assert_eq!(focused(&rt), "deny");
}

#[test]
fn fork_a_blur_that_closes_a_modal_holds_when_the_same_frame_commits_twice() {
    use rune::{text_input, TextEdit, TextStyle};
    #[derive(Default)]
    struct Palette { open: bool, told: bool, field: TextEdit }
    fn view(s: &Palette, _: &mut Cx<Palette>) -> El {
        col().key("root").size(300.0, 300.0)
            .child(button("opener").on_press(|s: &mut Palette, tx: &mut Tx| { s.open = true; tx.focus("field", true); }))
            .children(s.open.then(|| col().key("palette").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |s: &mut Palette| s.open = false)
                .child(text_input(&s.field, TextStyle::new(14.0, 400.0)).key("field").size(120.0, 30.0)
                    .on_focus_change(|s: &mut Palette, held, _: &mut Tx| s.told = !held)
                    .on_edit(|s: &mut Palette| &mut s.field)
                    .on_submit(|s: &mut Palette, tx: &mut Tx| { s.open = false; tx.blur(); }))))
    }
    let mut rt = Runtime::new(Palette::default(), view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    press(&mut rt, Key::Tab);
    press(&mut rt, Key::Text(" ".into()));
    assert_eq!(focused(&rt), "field");
    press(&mut rt, Key::Enter);
    rt.frame(0.0);
    assert!(!rt.state.open);
    assert_eq!(rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key), None);
}

#[test]
fn fork_a_modal_that_replaces_another_returns_focus_to_the_first_opener() {
    use rune::{text_input, TextEdit, TextStyle};
    #[derive(Default)]
    struct Modals { palette: bool, settings: bool, blur: bool, field: TextEdit }
    fn view(s: &Modals, _: &mut Cx<Modals>) -> El {
        col().key("root").size(300.0, 300.0)
            .child(button("opener").on_press(|s: &mut Modals| s.palette = true))
            .child(button("next"))
            .children(s.palette.then(|| col().key("palette").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |s: &mut Modals| s.palette = false)
                .child(button("pick").on_press(|s: &mut Modals, tx: &mut Tx| {
                    s.palette = false;
                    s.settings = true;
                    if s.blur { tx.blur() } else { s.field.focused = true }
                }))))
            .children(s.settings.then(|| col().key("settings").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |s: &mut Modals| { s.settings = false; s.field.focused = false; })
                .child(text_input(&s.field, TextStyle::new(14.0, 400.0)).key("field").size(120.0, 30.0)
                    .on_edit(|s: &mut Modals| &mut s.field))))
    }
    for blur in [true, false] {
        let mut rt = Runtime::new(Modals { blur, ..Modals::default() }, view, (300.0, 300.0), Env::new(true, 1.0));
        rt.frame(0.0);
        press(&mut rt, Key::Tab);
        assert_eq!(focused(&rt), "opener");
        press(&mut rt, Key::Text(" ".into()));
        while focused(&rt) != "pick" { press(&mut rt, Key::Tab); }
        press(&mut rt, Key::Text(" ".into()));
        assert!(!rt.state.palette && rt.state.settings);
        assert_eq!(focused(&rt), "field", "the new modal takes focus (blur: {blur})");
        press(&mut rt, Key::Escape);
        assert!(!rt.state.settings);
        assert_eq!(focused(&rt), "opener", "closing the replacement returns to the first modal's opener (blur: {blur})");
        press(&mut rt, Key::Tab);
        assert_eq!(focused(&rt), "next", "Tab continues from the opener (blur: {blur})");
    }
}

#[test]
fn fork_a_press_beside_a_modals_autofocused_control_leaves_the_keyboard_there() {
    fn view(_: &(), _: &mut Cx<()>) -> El {
        col().key("root").size(300.0, 300.0)
            .child(col().key("sheet").role("dialog").absolute(100.0, 100.0).size(150.0, 100.0)
                .modal(true, |_: &mut ()| ())
                .child(button("close"))
                .child(button("field").autofocus()))
    }
    let mut rt = Runtime::new((), view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    assert_eq!(focused(&rt), "field");
    rt.pointer_down(220.0, 180.0);
    rt.pointer_up(220.0, 180.0);
    rt.frame(0.0);
    assert_eq!(focused(&rt), "field");
}
