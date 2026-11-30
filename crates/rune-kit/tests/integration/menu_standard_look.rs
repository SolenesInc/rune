//! A kit's standard menu look frames a standard menu and lays out its rows: corners, fill,
//! inset and row padding.
use rune::{Cx, El, Env, Runtime, text};
use rune_kit::{Kit, Menu, MenuItem, MenuMetrics, StandardMenu, root};

fn view(_: &(), _: &mut Cx<()>) -> El {
    let mut k = Kit::neutral(true);
    k.standard_menu = Some(StandardMenu { edge_alpha: 1.0, radius: 8.0, row_padding: (9.0, 6.0), row_radius: 5.0 });
    k.metrics.menu = Some(MenuMetrics { standard_padding: 5.0, ..MenuMetrics::kit(&k) });
    k.c.surface_menu = k.c.bg_base;
    let mut layer = Vec::new();
    let body = Menu::new("snooze").trigger(text("Snooze")).standard().item(MenuItem::new("For an hour")).open(true).build(&k, &mut layer);
    root(rune::col().w_full().h_full().child(body), layer)
}

#[test]
fn a_standard_menu_takes_its_frame_and_rows_from_the_kit_s_standard_menu_and_menu_fill() {
    let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let element = |key: &str| rt.elements().iter().find(|e| e.key.as_deref() == Some(key)).cloned().unwrap_or_else(|| panic!("no {key}"));
    let (frame, row) = (element("snooze-menu"), element("snooze-item0"));
    let neutral = Kit::neutral(true);
    assert_eq!((frame.radius, frame.fill), (8.0, neutral.c.bg_base));
    assert_eq!(row.radius, 5.0);
    let (menu, item) = (frame.rect, row.rect);
    let line = neutral.ty.text_small_medium.line_height;
    assert_eq!(item[0] - menu[0], 5.0, "the inset: {menu:?} {item:?}");
    assert_eq!(item[1] - menu[1], 5.0, "the inset: {menu:?} {item:?}");
    assert_eq!(item[3], line + 12.0, "{item:?}");
}
