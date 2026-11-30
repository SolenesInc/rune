use std::cell::RefCell;
use std::rc::Rc;

use super::report_unchanged;
use crate::frame::encoded::FrameReports;
use crate::window::host::app::{TypedWindowApp, WindowApp};
use crate::{App, AppSpec};

#[test]
fn on_frame_drawn_reads_the_runtime_an_unchanged_frame_shows() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = seen.clone();
    let spec = AppSpec::new("test", (100.0, 100.0), || 7u32, |_, _| crate::el().key("box").size(20.0, 20.0));
    let mut app = TypedWindowApp::from_app(App::new(spec), std::sync::Arc::new(|| {}));
    app.on_frame_drawn = Some(Box::new(move |rt: &crate::Runtime<u32>| sink.borrow_mut().push((rt.state, rt.find("box").is_some()))));
    app.rt.frame(0.0);
    app.inspect_frame();
    app.rt.state = 8;
    let mut reports = FrameReports::new(None, Some("main"));
    report_unchanged(&mut reports, &mut app, None);
    assert_eq!(*seen.borrow(), vec![(7, true), (8, true)], "an unchanged frame leaves on screen what the runtime built");
}
