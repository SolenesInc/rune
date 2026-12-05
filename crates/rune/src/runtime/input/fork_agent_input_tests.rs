//! `Tx::press_in` and `Tx::drag_in` reach the handlers inside their element, past what covers
//! it, and leave the pointer, hover and keyboard focus where the person left them.

use crate::{Cx, Drag, El, Env, Phase, Runtime, TextEdit, TextStyle, col, el, text_input};

#[derive(Default)]
struct S {
    field: TextEdit,
    pressed: u32,
    covered: u32,
    outside: u32,
    drags: Vec<(Phase, f32, f32)>,
}

fn view(s: &S, _: &mut Cx<S>) -> El {
    col()
        .size(300.0, 300.0)
        .child(text_input(&s.field, TextStyle::new(14.0, 400.0)).key("field").w_full().on_edit(|s: &mut S| &mut s.field))
        .child(
            el().key("tile").size(200.0, 100.0)
                .child(el().key("button").size(50.0, 30.0).on_press(|s: &mut S| s.pressed += 1))
                .child(el().key("card").size(50.0, 30.0).on_drag(|s: &mut S, d: &mut Drag, _| s.drags.push((d.phase, d.dx, d.dy)))),
        )
        .child(el().key("outside").size(50.0, 30.0).on_press(|s: &mut S| s.outside += 1))
        .child(el().key("cover").pin(Some(0.0), Some(0.0), None, None).size(300.0, 300.0).on_press(|s: &mut S| s.covered += 1))
}

fn center(rt: &Runtime<S>, key: &str) -> [f32; 2] {
    let (x, y) = rt.find(key).unwrap();
    [x, y]
}

#[test]
fn fork_an_agent_press_and_drag_reach_the_tile_and_leave_the_person_s_pointer_and_focus() {
    let mut rt = Runtime::new(S::default(), view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(1.0 / 60.0);
    rt.pointer_move(5.0, 290.0);
    rt.frame(2.0 / 60.0);
    let (focus, pointer) = (rt.kbd.focus.path().map(str::to_owned), rt.pointer());
    assert!(focus.as_deref().is_some_and(|p| p.ends_with("field")), "the field holds the keyboard, at {focus:?}");

    let (button, card, outside) = (center(&rt, "button"), center(&rt, "card"), center(&rt, "outside"));
    rt.update(|_, tx| {
        tx.press_in("tile", button);
        tx.drag_in("tile", card, [card[0] + 40.0, card[1] + 10.0]);
        tx.press_in("tile", outside);
    });
    rt.frame(3.0 / 60.0);

    assert_eq!((rt.state.pressed, rt.state.covered, rt.state.outside), (1, 0, 0), "the press reaches the button under the cover, and nothing outside the tile");
    assert_eq!(rt.state.drags, [(Phase::Down, 0.0, 0.0), (Phase::Move, 40.0, 10.0), (Phase::Up, 40.0, 10.0)]);
    assert_eq!(rt.kbd.focus.path().map(str::to_owned), focus, "the field keeps the keyboard");
    assert_eq!(rt.pointer(), pointer, "the pointer stays where the person left it");
}
