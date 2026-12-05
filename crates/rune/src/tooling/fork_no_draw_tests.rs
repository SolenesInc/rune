// Fork tests for `--no-draw` (fork_no_draw.rs).

use std::path::PathBuf;

use serde_json::{Value, json};

use super::super::{Args, headless, headless_run};
use crate::{AppSpec, Color, Cx, El, el, text};

fn dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rune-fork-no-draw-{tag}-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read(path: PathBuf) -> Value {
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

fn args(list: &[&str]) -> Args {
    Args::parse_from(list.iter().map(|s| s.to_string()).collect())
}

#[test]
fn fork_no_draw_refuses_an_output_made_of_pixels_and_a_run_that_opens_a_window() {
    let tree = Args { no_draw: true, tree: Some("t.json".into()), ..Default::default() };
    assert_eq!(tree.validate(), Ok(()));
    let script = Args { no_draw: true, script: Some("s.json".into()), ..Default::default() };
    assert_eq!(script.validate(), Ok(()));
    for (flag, a) in [
        ("--snap", Args { snap: Some("s.png".into()), ..tree.clone() }),
        ("--out", Args { out: Some("frames".into()), ..tree.clone() }),
        ("--video", Args { video: Some("v.mp4".into()), ..tree.clone() }),
        ("--strip", Args { strip: Some("s.png".into()), ..tree.clone() }),
        ("--first-pixels", Args { first_pixels: true, ..tree.clone() }),
    ] {
        let refusal = a.validate().expect_err(flag);
        assert!(refusal.contains(flag), "{flag}: {refusal}");
    }
    let windowed = Args { no_draw: true, ..Default::default() };
    assert!(windowed.validate().expect_err("a windowed run").contains("headless"));
    assert!(args(&["--no-draw", "--tree", "t.json"]).no_draw, "the flag is Rune's, not passed to the app");
}

/// A counter a press raises, a label that eases in, and a press that asks for the frame's pixels.
#[derive(Default)]
struct S {
    count: u32,
    captured: String,
}

fn view(s: &S, _: &mut Cx<S>) -> El {
    el().w_full()
        .h_full()
        .fill(Color::BLACK)
        .child(text(format!("count {}", s.count)).key("count").absolute(10.0, 10.0))
        .child(text(s.captured.clone()).key("captured").absolute(10.0, 40.0))
        .child(el().key("raise").absolute(10.0, 80.0).size(60.0, 24.0).fill(Color::WHITE).on_press(|s: &mut S| s.count += 1))
        .child(
            el().key("capture")
                .absolute(100.0, 80.0)
                .size(60.0, 24.0)
                .fill(Color::WHITE)
                .on_press_tx(|_: &mut S, tx| {
                    tx.capture_frame(|s: &mut S, result, _| {
                        s.captured = match result {
                            Ok(px) => format!("{}x{}", px.width, px.height),
                            Err(e) => format!("{e:?}"),
                        };
                    })
                }),
        )
}

/// The trees at `mark:one`, `mark:two` and the end of one run, drawn or not.
fn run(tag: &str, draw: bool) -> [Value; 3] {
    let dir = dir(tag);
    let script = dir.join("script.json");
    std::fs::write(
        &script,
        json!([
            {"t": 0.1, "type": "tap", "key": "raise"},
            {"t": 0.2, "type": "mark", "name": "one"},
            {"t": 0.3, "type": "tap", "key": "raise"},
            {"t": 0.4, "type": "tap", "key": "capture"},
            {"t": 0.6, "type": "mark", "name": "two"},
        ])
        .to_string(),
    )
    .unwrap();
    let tree = dir.join("tree.json");
    let mut list = vec!["--script", script.to_str().unwrap(), "--tree", tree.to_str().unwrap(), "--tree-at", "mark:one,mark:two", "--scale", "1"];
    if !draw {
        list.push("--no-draw");
    }
    headless(crate::App::new(AppSpec::new("fork-no-draw", (200.0, 120.0), S::default, view)), args(&list));
    let trees = [read(dir.join("tree.0.json")), read(dir.join("tree.1.json")), read(tree)];
    std::fs::remove_dir_all(&dir).ok();
    trees
}

fn label(tree: &Value, key: &str) -> String {
    let elements = tree["elements"].as_array().unwrap_or_else(|| panic!("no elements in {tree}"));
    let node = elements.iter().find(|e| e["key"] == key).unwrap_or_else(|| panic!("no {key} in {tree}"));
    node["text"].as_str().unwrap_or_default().to_owned()
}

/// What differs on purpose: the capture's answer, its text and the label's width.
fn without_capture(mut tree: Value) -> Value {
    tree["elements"].as_array_mut().unwrap().retain(|e| e["key"] != "captured");
    tree["accessibility"]["children"].as_array_mut().unwrap().retain(|e| e["key"] != "captured");
    tree
}

#[test]
fn fork_no_draw_writes_the_trees_a_drawn_run_writes_and_answers_a_capture_with_an_error() {
    if !crate::render::Gpu::test_adapter_available() {
        return;
    }
    let _turn = headless_run::test_turn();
    let drawn = run("drawn", true);
    let free = run("free", false);
    assert_eq!(label(&drawn[0], "count"), "count 1");
    assert_eq!(label(&drawn[1], "count"), "count 2");
    assert_eq!(label(&drawn[1], "captured"), "200x120", "a drawn run's capture has the frame");
    assert!(label(&free[1], "captured").contains("--no-draw"), "{}", label(&free[1], "captured"));
    for (i, (drawn, free)) in drawn.into_iter().zip(free).enumerate() {
        assert_eq!(without_capture(drawn), without_capture(free), "tree {i}");
    }
}

#[test]
fn fork_no_draw_on_a_desktop_writes_the_tree_a_drawn_run_writes() {
    if !crate::render::Gpu::test_adapter_available() {
        return;
    }
    let _turn = headless_run::test_turn();
    let dir = dir("desktop");
    let backdrop = dir.join("backdrop.png");
    ::image::RgbaImage::from_pixel(240, 160, ::image::Rgba([128, 128, 128, 255])).save(&backdrop).unwrap();
    let script = dir.join("script.json");
    std::fs::write(
        &script,
        r#"[{"t": 0.1, "type": "tap", "key": "raise", "window": "back"}, {"t": 0.2, "type": "mark", "name": "one"}, {"t": 0.25, "type": "tap", "key": "capture", "window": "back"}]"#,
    )
    .unwrap();
    let render = |tag: &str, draw: bool| {
        let tree = dir.join(format!("{tag}.json"));
        let mut list = vec!["--desktop", backdrop.to_str().unwrap(), "--script", script.to_str().unwrap(), "--scale", "1", "--at", "0.4", "--tree", tree.to_str().unwrap(), "--tree-at", "mark:one"];
        if !draw {
            list.push("--no-draw");
        }
        crate::try_run_windows_with_args(crate::RunOptions::default(), list.into_iter().map(String::from), move |_| {
            [
                crate::WindowSpec::new("back", AppSpec::new("back", (200.0, 120.0), S::default, view))
                    .options(crate::WindowOptions { position: Some((20, 20)), ..Default::default() }),
                crate::WindowSpec::new("front", AppSpec::new("front", (40.0, 30.0), S::default, view))
                    .options(crate::WindowOptions { position: Some((200, 130)), ..Default::default() }),
            ]
        })
        .unwrap();
        [read(dir.join(format!("{tag}.0.json"))), read(tree)]
    };
    let drawn = render("drawn", true);
    let free = render("free", false);
    assert_eq!(label(&drawn[0], "count"), "count 1");
    assert!(label(&drawn[1], "captured").contains('x'), "a drawn run's capture has the frame: {}", label(&drawn[1], "captured"));
    assert!(label(&free[1], "captured").contains("--no-draw"), "{}", label(&free[1], "captured"));
    for (i, (drawn, free)) in drawn.into_iter().zip(free).enumerate() {
        assert_eq!(without_capture(drawn), without_capture(free), "tree {i}");
    }
    std::fs::remove_dir_all(&dir).ok();
}
