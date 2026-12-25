//! `Cx::labelled_buttons_keep_text`: a row that is one labelled button still reads what else it
//! says, but not the words its label already holds.

use rune::{Cx, El, Env, Runtime, row, text};

fn view(keeps: &bool, cx: &mut Cx<bool>) -> El {
    if *keeps {
        cx.labelled_buttons_keep_text();
    }
    row()
        .key("agent")
        .role("button")
        .label("Fix the uploader")
        .on_press(|_: &mut bool| {})
        .child(text("Fix the uploader").key("title"))
        .child(text("5m").key("age"))
}

#[test]
fn a_labelled_button_reads_the_text_its_label_does_not_say() {
    let mut rt = Runtime::new(true, view, (300.0, 40.0), Env::new(true, 1.0));
    rt.frame(0.0);
    let read = |rt: &Runtime<bool>| {
        let tree = rt.accessibility_json().to_string();
        ["title", "age"].map(|key| tree.contains(&format!("\"{key}\"")))
    };
    assert_eq!(read(&rt), [false, true]);
    rt.update(|keeps, _| *keeps = false);
    rt.frame(0.0);
    assert_eq!(read(&rt), [false, false], "without it, the label alone");
}
