//! `El::on_focus_lost` also runs when a rebuild removes the focused element, as when focus
//! leaves it for another element or with the window.
use super::*;

#[derive(Default)]
struct Form {
    edit: crate::TextEdit,
    blurs: usize,
    gone: bool,
}

fn view(s: &Form, _: &mut Cx<Form>) -> El {
    col()
        .size(300.0, 200.0)
        .child(el().key("heading").size(200.0, 30.0))
        .children((!s.gone).then(|| {
            crate::text_input(&s.edit, crate::TextStyle::new(14.0, 400.0))
                .key("field")
                .size(200.0, 40.0)
                .on_edit(|s: &mut Form| &mut s.edit)
                .on_focus_lost(|s: &mut Form, _| s.blurs += 1)
        }))
        .child(el().key("next").size(200.0, 30.0).focusable(true))
}

fn focused(rt: &Runtime<Form>) -> Option<String> {
    rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
}

#[test]
fn a_focused_field_a_rebuild_removes_runs_its_on_focus_lost_once() {
    let mut rt = Runtime::new(Form::default(), view, (300.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(0.0);
    assert_eq!(focused(&rt).as_deref(), Some("field"));
    rt.update(|s, _| s.gone = true);
    rt.frame(0.0);
    rt.frame(0.0);
    assert_ne!(focused(&rt).as_deref(), Some("field"));
    assert_eq!(rt.state.blurs, 1);
}


#[derive(Default)]
struct Swap {
    swapped: bool,
    pointer_on: Vec<Option<String>>,
}

fn swapped_for_more(s: &Swap, _: &mut Cx<Swap>) -> El {
    let first = if s.swapped {
        col().key("many").size(100.0, 20.0).children((0..40).map(|i| el().key(format!("row-{i}")).size(1.0, 0.5)))
    } else {
        el().key("keys").size(100.0, 20.0).focusable(true)
            .on_focus_lost(|s: &mut Swap, tx| s.pointer_on.push(tx.hovered().map(str::to_owned)))
    };
    col().size(300.0, 200.0).child(first).child(el().key("under").size(100.0, 40.0).on_press(|_: &mut Swap| {}))
}

#[test]
fn a_removed_element_hears_what_the_pointer_was_on_when_more_elements_replace_it() {
    let mut rt = Runtime::new(Swap::default(), swapped_for_more, (300.0, 200.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.pointer_move(50.0, 40.0);
    rt.update(|_, tx| tx.focus("keys", false));
    rt.frame(0.0);

    rt.update(|s, tx| {
        tx.instant();
        s.swapped = true;
    });
    rt.frame(0.0);

    assert_eq!(rt.state.pointer_on, [Some("under".to_owned())]);
}
