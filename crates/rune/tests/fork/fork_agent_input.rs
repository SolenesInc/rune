//! `Tx::point_in`, `Tx::press_in` and `Tx::drag_in` reach the handlers inside their element, past
//! what covers it, and leave the pointer, hover and keyboard focus where the person left them.

use rune::{Cx, Drag, El, Env, Phase, Runtime, TextEdit, TextStyle, Tx, col, el, input_tag, text_input};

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

fn center<T: 'static>(rt: &Runtime<T>, key: &str) -> [f32; 2] {
    let (x, y) = rt.find(key).unwrap();
    [x, y]
}

#[test]
fn an_agent_press_and_drag_reach_the_tile_and_leave_the_person_s_pointer_and_focus() {
    let mut rt = Runtime::new(S::default(), view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|_, tx| tx.focus("field", false));
    rt.frame(1.0 / 60.0);
    rt.pointer_move(5.0, 290.0);
    rt.frame(2.0 / 60.0);
    let focused = |rt: &Runtime<S>| rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key);
    let (focus, pointer) = (focused(&rt), rt.pointer());
    assert!(focus.as_deref() == Some("field"), "the field holds the keyboard, at {focus:?}");

    let (button, card, outside) = (center(&rt, "button"), center(&rt, "card"), center(&rt, "outside"));
    rt.update(|_, tx| {
        tx.press_in("tile", button);
        tx.drag_in("tile", card, [card[0] + 40.0, card[1] + 10.0]);
        tx.press_in("tile", outside);
    });
    rt.frame(3.0 / 60.0);

    assert_eq!((rt.state.pressed, rt.state.covered, rt.state.outside), (1, 0, 0), "the press reaches the button under the cover, and nothing outside the tile");
    assert_eq!(rt.state.drags, [(Phase::Down, 0.0, 0.0), (Phase::Move, 40.0, 10.0), (Phase::Up, 40.0, 10.0)]);
    assert_eq!(focused(&rt), focus, "the field keeps the keyboard");
    assert_eq!(rt.pointer(), pointer, "the pointer stays where the person left it");
}

#[derive(Default)]
struct Moves {
    heard: Vec<(&'static str, f32, f32, bool)>,
    hovered: u32,
}

fn moves_view(_: &Moves, _: &mut Cx<Moves>) -> El {
    col()
        .size(300.0, 300.0)
        .child(
            el().key("tile").size(200.0, 100.0)
                .on_pointer_move_local(|s: &mut Moves, p, _| s.heard.push(("tile", p.x, p.y, p.pressing)))
                .child(
                    el().key("canvas").size(100.0, 50.0)
                        .on_pointer_move_local(|s: &mut Moves, p, _| s.heard.push(("canvas", p.x, p.y, p.pressing)))
                        .on_hover_change(|s: &mut Moves, _: bool, _| s.hovered += 1),
                ),
        )
        .child(el().key("outside").size(50.0, 30.0).on_pointer_move_local(|s: &mut Moves, p, _| s.heard.push(("outside", p.x, p.y, p.pressing))))
        .child(el().key("cover").pin(Some(0.0), Some(0.0), None, None).size(300.0, 300.0).on_press(|_: &mut Moves| {}))
}

#[test]
fn an_agent_pointer_moves_inside_the_tile_alone_and_a_press_and_drag_move_it_first() {
    let mut rt = Runtime::new(Moves::default(), moves_view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.pointer_move(5.0, 290.0);
    rt.frame(1.0 / 60.0);
    rt.state.heard.clear();
    let pointer = rt.pointer();

    let (tile, outside) = (rt.find("tile").unwrap(), rt.find("outside").unwrap());
    let canvas = rt.find("canvas").unwrap();
    let at = [canvas.0 - 50.0 + 10.0, canvas.1 - 25.0 + 20.0];
    rt.update(|_, tx| {
        tx.point_in("tile", at);
        tx.point_in("tile", [outside.0, outside.1]);
    });
    rt.frame(2.0 / 60.0);
    assert_eq!(rt.state.heard, [("tile", 10.0, 20.0, false), ("canvas", 10.0, 20.0, false)], "the move reaches the canvas and the tile around it, under the cover, and nothing outside the tile");
    assert_eq!(rt.pointer(), pointer, "the pointer stays where the person left it");
    assert_eq!(rt.state.hovered, 0, "hover keeps following the person's pointer");

    rt.state.heard.clear();
    let below = [tile.0, tile.1 + 40.0];
    rt.update(|_, tx| {
        tx.press_in("tile", below);
        tx.drag_in("tile", at, [at[0] + 30.0, at[1] + 5.0]);
    });
    rt.frame(3.0 / 60.0);
    let local = |x: f32, y: f32| [x - (tile.0 - 100.0), y - (tile.1 - 50.0)];
    let [bx, by] = local(below[0], below[1]);
    assert_eq!(
        rt.state.heard,
        [
            ("tile", bx, by, false),
            ("tile", 10.0, 20.0, false),
            ("canvas", 10.0, 20.0, false),
            ("tile", 40.0, 25.0, true),
            ("canvas", 40.0, 25.0, true),
            ("tile", 40.0, 25.0, false),
            ("canvas", 40.0, 25.0, false),
        ],
        "a press moves the pointer to its point; a drag moves it to its start, to its end with the button down, and lets go there",
    );
    assert_eq!(rt.pointer(), pointer, "the pointer stays where the person left it");
}

#[derive(Default)]
struct Tagged {
    heard: Vec<(&'static str, Option<String>)>,
}

fn tagged_view(_: &Tagged, _: &mut Cx<Tagged>) -> El {
    fn hear(at: &'static str) -> impl Fn(&mut Tagged, &mut Tx) + 'static {
        move |s, tx| s.heard.push((at, input_tag::current().map(|tag| tag.to_string())))
    }
    let (moved, dragged) = (hear("move"), hear("drag"));
    col().size(300.0, 300.0).child(
        el().key("tile").size(200.0, 100.0)
            .child(el().key("button").size(50.0, 30.0).on_press(hear("press")))
            .child(
                el().key("card").size(50.0, 30.0)
                    .on_pointer_move_local(move |s: &mut Tagged, _, tx: &mut Tx| moved(s, tx))
                    .on_drag(move |s: &mut Tagged, _: &mut Drag, tx: &mut Tx| dragged(s, tx)),
            ),
    )
}

#[test]
fn a_tag_reaches_the_handlers_of_the_input_sent_under_it_and_no_other() {
    let mut rt = Runtime::new(Tagged::default(), tagged_view, (300.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let (button, card) = (center(&rt, "button"), center(&rt, "card"));
    let press = |rt: &mut Runtime<Tagged>| {
        rt.pointer_down(button[0], button[1]);
        rt.pointer_up(button[0], button[1]);
    };

    press(&mut rt);
    rt.update(|_, tx| {
        {
            let _one = input_tag::scope(Some("one".into()));
            tx.press_in("tile", button);
        }
        tx.press_in("tile", button);
        let _two = input_tag::scope(Some("two".into()));
        tx.drag_in("tile", card, [card[0] + 10.0, card[1]]);
    });
    assert_eq!(input_tag::current(), None, "the tag ends with its scope");
    press(&mut rt);
    rt.frame(1.0 / 60.0);

    let presses: Vec<_> = rt.state.heard.iter().filter(|(at, _)| *at == "press").map(|(_, tag)| tag.as_deref()).collect();
    assert_eq!(presses.iter().filter(|tag| **tag == Some("one")).count(), 1, "{presses:?}");
    assert_eq!(presses.iter().filter(|tag| tag.is_none()).count(), 3, "the person's presses and an untagged one: {presses:?}");
    let others: Vec<_> = rt.state.heard.iter().filter(|(at, _)| *at != "press").collect();
    assert!(others.len() >= 5 && others.iter().all(|(_, tag)| tag.as_deref() == Some("two")), "{others:?}");
}
