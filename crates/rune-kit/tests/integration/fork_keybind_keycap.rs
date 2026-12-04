//! A kit's keycap draws each key of a keybind, in place of the kit's own cap.
use rune::{Cx, El, Env, Runtime, row};
use rune_kit::{Keybind, Kit, root};

fn wide_cap(_: &Kit, _: String) -> El {
    row().size(30.0, 20.0)
}

fn view(_: &(), _: &mut Cx<()>) -> El {
    let mut k = Kit::neutral(true);
    k.keycap = Some(wide_cap);
    root(rune::col().w_full().h_full().child(Keybind::new(&["⌘", "k"]).build(&k)), Vec::new())
}

#[test]
fn a_kit_s_keycap_draws_each_key() {
    let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    assert!(elements.iter().any(|e| e.role == "group" && e.label.as_deref() == Some("⌘ k")), "the keybind says its keys");
    let cap = |key: &str| elements.iter().find(|e| e.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("no {key}")).rect;
    let (first, second) = (cap("key0"), cap("key1"));
    assert_eq!((first[2], second[2]), (30.0, 30.0), "{first:?} {second:?}");
    assert_eq!(second[0] - (first[0] + first[2]), 2.0, "two caps 2 points apart: {first:?} {second:?}");
}
