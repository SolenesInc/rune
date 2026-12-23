//! What holds a `PopupList`'s rows is no control: it only keeps a press between rows from
//! reaching what lies under the list, so assistive technology meets no button there.

use rune::rune_json::Value;
use rune::{Cx, El, Env, Runtime, TextEdit, col};
use rune_kit::{Kit, PopupItem, PopupList, TextInput};

#[derive(Default)]
struct State {
    zone: TextEdit,
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = Kit::neutral(true);
    let mut layers = Vec::new();
    let field = TextInput::new(&s.zone)
        .label("Time zone")
        .on_edit(|s: &mut State| &mut s.zone)
        .build(&k)
        .key("zone");
    PopupList::new("zones", "zone")
        .label("Time zones")
        .items([PopupItem::new("utc", "UTC"), PopupItem::new("gmt", "GMT")])
        .on_choose(|_: &mut State, _: &str, _| {})
        .build(&k, &mut layers);
    col().w_full().h_full().child(field).children(layers)
}

fn node<'a>(tree: &'a Value, key: &str) -> Option<&'a Value> {
    if tree["key"] == key {
        return Some(tree);
    }
    tree["children"].as_array()?.iter().find_map(|child| node(child, key))
}

#[test]
fn a_popup_list_s_content_is_no_button() {
    let mut rt = Runtime::new(State::default(), view, (400.0, 400.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let tree = rt.accessibility_json();
    let content = node(&tree, "zones-content").expect("the list shows");
    assert_eq!(content["role"], "group", "{content}");
}
