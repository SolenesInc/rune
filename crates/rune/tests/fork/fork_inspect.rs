//! `AppHandle::inspect` as the window's drain runs it: a tool reads and drives a live window.
use std::sync::mpsc::channel;

use rune::{App, AppSpec, Cx, El, Env, Runtime, el};

fn app(view: fn(&u32, &mut Cx<u32>) -> El) -> App<u32> { App::new(AppSpec::new("t", (100.0, 100.0), || 0u32, view)) }

/// The frames the window is asked for, one answer per inspection.
fn drain(app: &App<u32>, rt: &mut Runtime<u32>) -> Vec<bool> {
    let mut frames = Vec::new();
    app.handle().shared.drain_window(rt, |frame| frames.push(frame));
    frames
}

/// A press one inspection feeds the window is handled before the next inspection reads it, with
/// no frame between. The press asks the window for a frame; the read asks for none.
#[test]
fn fork_an_inspection_s_input_is_handled_before_the_next_inspection_reads() {
    fn view(_: &u32, _: &mut Cx<u32>) -> El { el().key("button").w(40.0).h(20.0).on_press(|n: &mut u32| *n += 1) }
    let app = app(view);
    let mut rt = Runtime::new(0u32, view, (100.0, 100.0), Env::default());
    rt.frame(0.0);
    let (read, seen) = channel();
    app.handle().inspect(|rt| {
        let (x, y) = rt.find("button").expect("laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    });
    app.handle().inspect(move |rt| read.send(rt.state).unwrap());
    assert_eq!(drain(&app, &mut rt), [true, false], "the press asks for a frame, the read for none");
    assert_eq!(seen.recv().unwrap(), 1, "the second inspection saw the press");
}

/// A covered window builds no view for an update until it shows again; an inspection builds it
/// first, so it reads the update, and asks for a frame to show it.
#[test]
fn fork_an_inspection_reads_the_view_an_update_built_without_a_frame() {
    fn view(n: &u32, _: &mut Cx<u32>) -> El { el().key(format!("count-{n}")).w(40.0).h(20.0) }
    let app = app(view);
    let mut rt = Runtime::new(0u32, view, (100.0, 100.0), Env::default());
    rt.frame(0.0);
    let (read, seen) = channel();
    app.handle().update(|n, _| *n += 1);
    app.handle().inspect(move |rt| read.send(rt.find("count-1").is_some()).unwrap());
    app.handle().inspect(|_| {});
    assert_eq!(drain(&app, &mut rt), [true, true, false], "the update and the inspection that built it ask for a frame");
    assert!(seen.recv().unwrap(), "the inspection read the updated view");
}
