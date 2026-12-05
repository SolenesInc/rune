//! Fork: with `--chrome`, each tree a headless run writes (`--tree` and each `--tree-at`)
//! carries `chrome`: the traffic-light rects, or `null` for a window without them, and the
//! elements overlapping them at that tree's frame, from the scan the stderr report runs once at
//! `--at`. An app's tests check the clearance at every mark of one run; the tree carries each
//! element's unclipped `rect`, and only the runtime holds the clipped `visible` rect the scan
//! reads. `--desktop` trees do not carry it.

use serde_json::{Value, json};

use super::r2;
use crate::runtime::RuntimeCore;

/// The `chrome` field of a `--chrome` tree, for a window `width` points wide.
pub(super) fn chrome_json(rt: &RuntimeCore, width: f32) -> Value {
    let lights = rt
        .headless_chrome_current()
        .traffic_light_rects_in(width, crate::labels::rtl());
    let overlaps: Vec<Value> = lights
        .iter()
        .flat_map(|l| super::headless::traffic_light_overlaps(rt, l))
        .map(|(path, visible)| json!({"path": path, "visible": visible.map(r2)}))
        .collect();
    json!({"trafficLights": lights.map(|l| l.map(|r| r.map(r2))), "overlaps": overlaps})
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use serde_json::{Value, json};

    use super::super::{Args, headless, headless_run};
    use crate::{AppSpec, Color, Cx, El, Titlebar, el, text};

    fn dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("rune-fork-chrome-{tag}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read(path: PathBuf) -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())),
        )
        .unwrap()
    }

    /// A label under the traffic lights until a press moves it clear.
    fn view(moved: &bool, _: &mut Cx<bool>) -> El {
        let at = if *moved { (100.0, 100.0) } else { (14.0, 12.0) };
        el().w_full()
            .h_full()
            .fill(Color::BLACK)
            .child(text("Label").key("label").absolute(at.0, at.1))
            .child(
                el().key("move")
                    .absolute(100.0, 60.0)
                    .size(40.0, 20.0)
                    .fill(Color::WHITE)
                    .on_press(|s: &mut bool| *s = true),
            )
    }

    fn run(tag: &str, borderless: bool) -> (Value, Value, Value) {
        let dir = dir(tag);
        let script = dir.join("script.json");
        std::fs::write(
            &script,
            json!([
                {"t": 0.1, "type": "mark", "name": "under"},
                {"t": 0.2, "type": "tap", "key": "move"},
                {"t": 0.4, "type": "mark", "name": "clear"},
            ])
            .to_string(),
        )
        .unwrap();
        let tree = dir.join("tree.json");
        let args = Args::parse_from(
            [
                "--script",
                script.to_str().unwrap(),
                "--tree",
                tree.to_str().unwrap(),
                "--tree-at",
                "mark:under,mark:clear",
                "--chrome",
                "--scale",
                "1",
            ]
            .map(str::to_owned)
            .to_vec(),
        );
        let spec = AppSpec::new("fork-chrome-tree", (240.0, 160.0), || false, view);
        let mut app = crate::App::new(spec).titlebar(Titlebar::new(36.0));
        if borderless {
            app = app.window_options(crate::WindowOptions {
                borderless: true,
                ..Default::default()
            });
        }
        headless(app, args);
        let trees = (
            read(dir.join("tree.0.json")),
            read(dir.join("tree.1.json")),
            read(tree),
        );
        std::fs::remove_dir_all(&dir).ok();
        trees
    }

    #[test]
    fn fork_with_chrome_each_tree_carries_the_traffic_lights_and_what_overlaps_them_at_its_moment()
    {
        if !crate::render::Gpu::test_adapter_available() {
            return;
        }
        let _turn = headless_run::test_turn();
        let (under, clear, end) = run("lights", false);
        for tree in [&under, &clear, &end] {
            assert_eq!(
                tree["chrome"]["trafficLights"].as_array().map(Vec::len),
                Some(3),
                "{}",
                tree["chrome"]
            );
        }
        let paths = |tree: &Value| -> Vec<String> {
            tree["chrome"]["overlaps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|o| o["path"].as_str().unwrap().to_owned())
                .collect()
        };
        assert!(
            paths(&under).iter().any(|p| p.ends_with("label")),
            "under: {}",
            under["chrome"]
        );
        assert!(paths(&clear).is_empty(), "clear: {}", clear["chrome"]);
        assert!(paths(&end).is_empty(), "end: {}", end["chrome"]);
    }

    #[test]
    fn fork_with_chrome_a_window_without_traffic_lights_reports_none() {
        if !crate::render::Gpu::test_adapter_available() {
            return;
        }
        let _turn = headless_run::test_turn();
        let (under, _, _) = run("borderless", true);
        assert_eq!(
            under["chrome"],
            json!({"trafficLights": null, "overlaps": []})
        );
    }
}
