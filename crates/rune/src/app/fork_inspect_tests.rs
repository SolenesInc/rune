use super::inspect;
use crate::{App, AppSpec, Runtime, el};

/// `AppHandle::inspect` as the window's drain runs it: a press one inspection feeds the window
/// is handled before the next inspection reads it, with no frame between. The press asks the
/// window for a frame; the read asks for none.
#[test]
fn an_inspection_s_input_is_handled_before_the_next_inspection_reads() {
    fn view(_: &u32, _: &mut crate::Cx<u32>) -> crate::El {
        el().key("button").w(40.0).h(20.0).on_press(|n: &mut u32| *n += 1)
    }
    let app = App::new(AppSpec::new("t", (100.0, 100.0), || 0u32, view));
    let (handle, shared) = (app.handle(), app.shared.clone());
    let mut rt = Runtime::new(0u32, view, (100.0, 100.0), crate::Env::default());
    rt.frame(0.0);
    let (read, seen) = std::sync::mpsc::channel();
    handle.inspect(|rt| {
        let (x, y) = rt.find("button").expect("laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
    });
    handle.inspect(move |rt| read.send(rt.state).unwrap());
    let mut inspections = shared.take_inspections().into_iter();
    assert!(inspect(&mut rt, inspections.next().unwrap()), "the press asks for a frame");
    assert!(!inspect(&mut rt, inspections.next().unwrap()), "the read asks for none");
    assert_eq!(seen.recv().unwrap(), 1, "the second inspection saw the press");
}

/// A covered window builds no view for an update until it shows again; an inspection builds it
/// first, so it reads the update, and asks for a frame to show it.
#[test]
fn an_inspection_reads_the_view_an_update_built_without_a_frame() {
    fn view(n: &u32, _: &mut crate::Cx<u32>) -> crate::El {
        el().key(format!("count-{n}")).w(40.0).h(20.0)
    }
    let app = App::new(AppSpec::new("t", (100.0, 100.0), || 0u32, view));
    let (handle, shared) = (app.handle(), app.shared.clone());
    let mut rt = Runtime::new(0u32, view, (100.0, 100.0), crate::Env::default());
    rt.frame(0.0);
    rt.update(|n, _| *n += 1);
    let (read, seen) = std::sync::mpsc::channel();
    handle.inspect(move |rt| read.send(rt.find("count-1").is_some()).unwrap());
    handle.inspect(|_| {});
    let mut inspections = shared.take_inspections().into_iter();
    assert!(inspect(&mut rt, inspections.next().unwrap()), "the update asks for a frame to show it");
    assert!(seen.recv().unwrap(), "the inspection read the updated view");
    assert!(!inspect(&mut rt, inspections.next().unwrap()), "a read of a built view asks for none");
}
