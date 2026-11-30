//! A standard menu draws its labels in the kit's menu text, ends a row with its quiet detail,
//! and sets a note under its items.
use rune::{Cx, El, Env, Runtime, text};
use rune_kit::{Kit, Menu, MenuItem, MenuLabel, root};

fn view(_: &(), _: &mut Cx<()>) -> El {
    let mut k = Kit::neutral(true);
    k.standard_menu_label = Some(MenuLabel { font: k.ty.text_small, ink: k.c.text_muted, focused_ink: k.c.text_strong });
    let mut layer = Vec::new();
    let body = Menu::new("snooze")
        .trigger(text("Snooze"))
        .standard()
        .item(MenuItem::new("For an hour").detail("11:00"))
        .note("esc cancel")
        .open(true)
        .build(&k, &mut layer);
    root(rune::col().w_full().h_full().child(body), layer)
}

#[test]
fn a_standard_menu_draws_its_labels_details_and_note_in_the_kit_s_menu_text() {
    let mut rt = Runtime::new((), view, (400.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let elements = rt.elements();
    let text_of = |said: &str| elements.iter().find(|e| e.text.as_deref() == Some(said)).cloned().unwrap_or_else(|| panic!("no text {said}"));
    let neutral = Kit::neutral(true);
    assert_eq!(text_of("For an hour").text_color, Some(neutral.c.text_muted));
    let detail = text_of("11:00");
    assert_eq!((detail.text_color, detail.opacity), (Some(neutral.c.text_faint), 0.75));
    assert_eq!(text_of("esc cancel").text_color, Some(neutral.c.text_muted));
    let row = elements.iter().find(|e| e.key.as_deref() == Some("snooze-item0")).expect("the item");
    assert_eq!(row.label.as_deref(), Some("For an hour"));
    assert_eq!(row.description.as_deref(), Some("11:00"));
    let (detail_right, row_right) = (detail.rect[0] + detail.rect[2], row.rect[0] + row.rect[2]);
    assert!(row_right - detail_right <= 9.0, "the detail ends the row: {:?} {:?}", detail.rect, row.rect);
}
