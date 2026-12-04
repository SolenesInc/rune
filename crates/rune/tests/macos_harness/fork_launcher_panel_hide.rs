//! A launcher panel (`WindowOptions::launcher_panel`) keeps a hidden app hidden: ⌘H holds while
//! the panel prewarms, opens and closes. Opens a native panel, so it only runs with
//! RUNE_GUI_TESTS=1 in a logged-in macOS GUI session.

#![allow(unsafe_code)]

pub fn main() { mac::main() }

#[cfg(target_os = "macos")]
mod mac {
    use std::time::Duration;
    use objc2::{class, msg_send, runtime::{AnyObject, Bool}};
    use rune::*;
    use crate::macos_support::{on_main, wait};

    const SIZE: (f32, f32) = (240.0, 160.0);
    const AT: (f32, f32) = (300.0, 300.0);

    fn view(_: &(), _: &mut Cx<()>) -> El { el().w(SIZE.0).h(SIZE.1) }

    fn shared_app() -> *mut AnyObject {
        // SAFETY: `sharedApplication` returns the live application object.
        unsafe { msg_send![class!(NSApplication), sharedApplication] }
    }

    fn app_hidden() -> bool {
        // SAFETY: invoked on the AppKit main thread (`on_main`); a plain boolean property.
        let hidden: Bool = unsafe { msg_send![shared_app(), isHidden] };
        hidden.as_bool()
    }

    fn hide_app() {
        // SAFETY: invoked on the AppKit main thread (`on_main`); `hide:` takes a nil sender.
        unsafe { let _: () = msg_send![shared_app(), hide: std::ptr::null::<AnyObject>()]; }
    }

    fn unhide_app() {
        // SAFETY: invoked on the AppKit main thread (`on_main`).
        unsafe { let _: () = msg_send![shared_app(), unhideWithoutActivation]; }
    }

    fn open(handle: &AppHandle<()>) {
        handle.place(DisplayTarget::Primary, OverlayPlacement::Rect { x: AT.0, y: AT.1, width: SIZE.0, height: SIZE.1 });
        handle.open();
        wait("the panel to show", || handle.is_visible());
        std::thread::sleep(Duration::from_millis(200));
    }

    fn a_hidden_app_stays_hidden(handle: &AppHandle<()>) {
        on_main(handle, hide_app);
        wait("the app to hide", || on_main(handle, app_hidden));
        std::thread::sleep(Duration::from_millis(500));
        assert!(on_main(handle, app_hidden), "the hidden launcher's prewarm unhid the app");
        open(handle);
        assert!(on_main(handle, app_hidden), "opening the panel unhid the app");
        handle.hide();
        wait("the panel to hide", || !handle.is_visible());
        assert!(on_main(handle, app_hidden), "closing the panel unhid the app");
        open(handle);
        handle.hide();
        std::thread::sleep(Duration::from_millis(300));
        assert!(on_main(handle, app_hidden), "closing the panel right after it opened unhid the app");
        println!("a hidden app stays hidden");
        on_main(handle, unhide_app);
    }

    pub fn main() {
        if std::env::var_os("RUNE_GUI_TESTS").is_none() {
            println!("fork_launcher_panel_hide: skipped (set RUNE_GUI_TESTS=1 in a GUI session)");
            return;
        }
        std::thread::spawn(|| { std::thread::sleep(Duration::from_secs(60)); eprintln!("timeout"); std::process::exit(2) });
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let app = App::new(AppSpec::new("launcher panel", SIZE, || (), view)).args(Vec::new()).keep_running()
            .configured_options(WindowOptions::launcher_panel())
            .on_ready(move |_| { let _ = ready_tx.send(()); });
        let handle = app.handle();
        std::thread::spawn(move || {
            let passed = std::panic::catch_unwind(|| {
                ready_rx.recv_timeout(Duration::from_secs(10)).expect("launcher ready");
                a_hidden_app_stays_hidden(&handle);
            })
            .is_ok();
            if !passed {
                eprintln!("fork_launcher_panel_hide failed");
                std::process::exit(1);
            }
            println!("fork_launcher_panel_hide: ok");
            handle.quit();
        });
        app.run();
    }
}
