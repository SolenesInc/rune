//! A menu's separators sit its separator inset inside its rows, in place of reaching its edges.
use rune::{Cx, El, Env, Runtime, text};
use rune_kit::{Kit, Menu, MenuItem, MenuMetrics, root};

fn view(_: &(), _: &mut Cx<()>) -> El {
    let mut k = Kit::neutral(true);
    k.metrics.menu = Some(MenuMetrics { standard_padding: 5.0, ..MenuMetrics::kit(&k) });
    let mut layer = Vec::new();
    let body = Menu::new("session")
        .trigger(text("Session"))
        .standard()
        .separator_inset(3.0)
        .item(MenuItem::new("Rename session"))
        .separator()
        .item(MenuItem::new("Close session"))
        .open(true)
        .build(&k, &mut layer);
    root(rune::col().w_full().h_full().child(body), layer)
}

#[test]
fn a_menus_separators_sit_its_separator_inset_inside_its_rows() {
    let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let element = |key: &str| rt.elements().iter().find(|e| e.key.as_deref() == Some(key)).cloned().unwrap_or_else(|| panic!("no {key}"));
    let (menu, rule) = (element("session-menu").rect, element("sep1").rect);
    assert_eq!(rule[0] - menu[0], 8.0, "{menu:?} {rule:?}");
    assert_eq!((menu[0] + menu[2]) - (rule[0] + rule[2]), 8.0, "{menu:?} {rule:?}");
}
