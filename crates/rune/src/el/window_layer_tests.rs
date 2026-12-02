use crate::{Cx, El, Env, Runtime, col, el, row};

#[derive(Default)]
struct S {
    layer_presses: usize,
    view_presses: usize,
}

fn button(key: &str) -> El {
    el().key(key)
        .size(120.0, 30.0)
        .role("button")
        .label(key)
        .focusable(true)
}

fn view(_: &S, _: &mut Cx<S>) -> El {
    row()
        .key("root")
        .size(600.0, 300.0)
        .gap(16.0)
        .child(
            col()
                .key("dialog")
                .size(160.0, 140.0)
                .role("dialog")
                .label("Dialog")
                .modal(false, |_: &mut S| {})
                .child(button("inside")),
        )
        .child(button("view-after").on_press(|s: &mut S| s.view_presses += 1))
        .child(
            col()
                .key("notice")
                .window_layer()
                .child(button("notice-action").on_press(|s: &mut S| s.layer_presses += 1)),
        )
}

fn find_a11y<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"] == key {
        return Some(node);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|c| find_a11y(c, key))
}

fn press<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    let e = rt
        .elements()
        .into_iter()
        .find(|e| e.key.as_deref() == Some(key))
        .unwrap();
    let (x, y) = (e.rect[0] + e.rect[2] * 0.5, e.rect[1] + e.rect[3] * 0.5);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.016);
}

#[test]
fn a_window_layer_stays_live_over_an_open_modal_while_the_rest_of_the_view_goes_inert() {
    let mut rt = Runtime::new(S::default(), view, (600.0, 300.0), Env::new(true, 1.0));
    rt.frame(0.0);
    rt.frame(0.016);

    let els = rt.elements();
    let inert = |k: &str| {
        els.iter()
            .find(|e| e.key.as_deref() == Some(k))
            .map(|e| e.inert)
    };
    assert_eq!(inert("notice-action"), Some(false));
    assert_eq!(inert("view-after"), Some(true));

    let a11y = rt.accessibility_json();
    assert!(find_a11y(&a11y, "notice-action").is_some());
    assert!(find_a11y(&a11y, "view-after").is_none());

    press(&mut rt, "notice-action");
    press(&mut rt, "view-after");
    assert_eq!((rt.state.layer_presses, rt.state.view_presses), (1, 0));
}
