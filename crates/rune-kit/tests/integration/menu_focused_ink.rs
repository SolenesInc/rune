//! The row the keys or the pointer reach draws its label in the kit's focused menu ink.
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, text};
use rune_kit::{Kit, Menu, MenuItem, MenuLabel, root};

fn view(open: &bool, _: &mut Cx<bool>) -> El {
    let mut k = Kit::neutral(true);
    k.standard_menu_label = Some(MenuLabel { font: k.ty.text_small, ink: k.c.text_muted, focused_ink: k.c.text_strong });
    let mut layer = Vec::new();
    let body = Menu::new("snooze")
        .trigger(text("Snooze"))
        .standard()
        .item(MenuItem::new("For an hour").key("hour"))
        .item(MenuItem::new("Until tomorrow").key("tomorrow"))
        .open(*open)
        .build(&k, &mut layer);
    root(rune::col().w_full().h_full().child(body), layer)
}

#[test]
fn the_row_the_keys_or_pointer_reach_draws_its_label_in_the_focused_ink() {
    let mut rt = Runtime::new(false, view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.update(|open, _| *open = true);
    rt.frame(2.0 / 60.0);
    let neutral = Kit::neutral(true);
    let (rest, lit) = (Some(neutral.c.text_muted), Some(neutral.c.text_strong));
    let inks = |rt: &Runtime<bool>| {
        let elements = rt.elements();
        let ink = |said: &str| elements.iter().find(|e| e.text.as_deref() == Some(said)).and_then(|e| e.text_color);
        (ink("For an hour"), ink("Until tomorrow"))
    };
    assert_eq!(inks(&rt), (rest, rest));

    rt.update(|_, tx| tx.focus("hour", true));
    rt.frame(3.0 / 60.0);
    assert_eq!(inks(&rt), (lit, rest));

    rt.key(KeyEvent { key: Key::Down, mods: Mods::default() });
    rt.frame(4.0 / 60.0);
    assert_eq!(inks(&rt), (rest, lit));

    let first = rt.elements().iter().find(|e| e.key.as_deref() == Some("hour")).expect("the first row").rect;
    rt.pointer_move(first[0] + first[2] / 2.0, first[1] + first[3] / 2.0);
    rt.frame(5.0 / 60.0);
    assert_eq!(inks(&rt), (lit, rest));
}
