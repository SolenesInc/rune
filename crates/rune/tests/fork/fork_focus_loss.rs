//! A window that loses the keyboard while its view is out of date.
use rune::{col, text_input, Cx, El, Env, Ime, Runtime, TextEdit, TextStyle};

#[derive(Default)]
struct Rename { field: Option<TextEdit>, said: String }

fn view(s: &Rename, _: &mut Cx<Rename>) -> El {
    col().key("root").size(300.0, 300.0).children(s.field.as_ref().map(|edit| {
        text_input(edit, TextStyle::new(14.0, 400.0)).key("field").size(120.0, 30.0)
            .on_edit(|s: &mut Rename| s.field.as_mut().expect("the field shows only while renaming"))
    }))
}

fn focused(rt: &Runtime<Rename>) -> Option<String> {
    rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
}

fn renaming() -> Runtime<Rename> {
    let state = Rename { field: Some(TextEdit::default()), ..Default::default() };
    let mut rt = Runtime::new(state, view, (300.0, 300.0), Env::new(true, 1.0));
    rt.window_focus(true);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some("field"));
    rt
}

#[test]
fn fork_a_covered_window_loses_the_keyboard_after_its_field_is_gone() {
    let ways: [fn(&mut Runtime<Rename>); 2] = [|rt| rt.window_focus(false), |rt| rt.keys_lost()];
    for lose in ways {
        let mut rt = renaming();
        rt.update(|s, _| s.field = None);
        rt.covered_wake();
        lose(&mut rt);
        rt.covered_wake();
        assert_eq!(focused(&rt), None);
        assert!(!rt.keys_queued(), "nothing keeps a covered window awake");
    }
}

#[test]
fn fork_a_composition_the_view_does_not_show_yet_still_ends_when_the_keyboard_goes() {
    let mut rt = renaming();
    rt.ime(Ime::Preedit("ni".into(), None, Vec::new()));
    rt.frame(0.0);
    rt.update(|s, _| s.said = "changed".into());
    rt.keys_lost();
    rt.frame(0.0);
    let edit = rt.state.field.as_ref().unwrap();
    assert!(!edit.is_composing());
    assert_eq!(edit.text, "ni");
}
