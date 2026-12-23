//! Another framework's event loop run nested in the app's own (`nested_loop`), which must return
//! before that framework can shut down.

/// Runs `run`, an event loop of another framework nested in the app's own (such as Chromium's
/// `CefRunMessageLoop`), so that a quit lets it return, and the framework shut down, before the
/// process ends. While `run` runs on macOS, AppKit's `terminate:` (the app menu's Quit, the Dock's,
/// a quit Apple Event, logout, or the framework's own) starts the app's quit, as
/// [`quitting`](crate::quitting) then says, and returns, and `applicationWillTerminate:` ends
/// nothing. The app ends `run` once `quitting()` holds. When `run` returns while the app quits
/// with a [`fast_exit`](crate::fast_exit), the default, the quit goes on at once, as AppKit's
/// `applicationWillTerminate:` would end it, and the app's run loop never turns again, so nothing
/// the framework left on it runs: `App::on_quit` runs, then `fast_exit`'s `last`, and the process
/// ends. `App::on_quit_request` hooks are not asked about a `terminate:` while `run` runs. Call it
/// on the main thread, outside the app's handlers, such as from a run loop timer.
pub fn nested_loop(run: impl FnOnce()) {
    #[cfg(target_os = "macos")]
    let nested = mac::Nested::enter();
    run();
    #[cfg(target_os = "macos")]
    nested.leave();
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod mac {
    use std::cell::Cell;

    use rune_objc::app_kit::NSApplication;
    use rune_objc::foundation::NSThread;
    use rune_objc::runtime::object_getClass;
    use rune_objc::{AnyObject, Class, Imp, Method, Sel, sel};

    use super::super::{After, Event, fast_exit_hook, mac::current_quit_reason, quitting, send};

    type Terminate = unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject);

    #[link(name = "objc", kind = "dylib")]
    unsafe extern "C" {
        fn class_getInstanceMethod(class: *const Class, selector: Sel) -> *mut Method;
        fn method_setImplementation(method: *mut Method, imp: Imp) -> Imp;
    }

    thread_local! {
        static NESTED: Cell<bool> = const { Cell::new(false) };
        static ORIGINAL: Cell<Option<Terminate>> = const { Cell::new(None) };
    }

    /// The nested loop runs: `terminate:` starts the quit, and `applicationWillTerminate:` ends nothing.
    pub(super) struct Nested {
        was: bool,
        ignored: bool,
    }

    impl Nested {
        pub(super) fn enter() -> Self {
            override_terminate();
            Nested {
                was: NESTED.replace(true),
                ignored: winit::platform::macos::set_will_terminate_ignored(true),
            }
        }

        pub(super) fn leave(self) {
            drop(self);
            if !NESTED.get() && quitting() && fast_exit_hook().is_some() {
                winit::platform::macos::exit_as_terminating();
            }
        }
    }

    impl Drop for Nested {
        fn drop(&mut self) {
            NESTED.set(self.was);
            winit::platform::macos::set_will_terminate_ignored(self.ignored);
        }
    }

    unsafe extern "C-unwind" fn terminate(app: *mut AnyObject, sel: Sel, sender: *mut AnyObject) {
        if !NESTED.get() {
            if let Some(original) = ORIGINAL.get() {
                // SAFETY: AppKit's `terminate:` with the arguments it was called with.
                unsafe { original(app, sel, sender) };
            }
            return;
        }
        if !quitting() {
            let _ = send(Event::Start { ending: false, after: After::Exit, reason: current_quit_reason() });
        }
    }

    fn override_terminate() {
        if ORIGINAL.get().is_some() || !NSThread::is_main_thread() {
            return;
        }
        // SAFETY: `NSThread::is_main_thread()` confirmed the main thread above. `terminate` has
        // `terminate:`'s signature and asks nothing more of its callers; the original is AppKit's
        // `terminate:` of the same signature, kept to call through.
        unsafe {
            let app = NSApplication::shared_application();
            let method = class_getInstanceMethod(object_getClass(app.as_objc_ptr()), sel!(terminate:));
            if method.is_null() {
                return;
            }
            let original = method_setImplementation(method, std::mem::transmute::<Terminate, Imp>(terminate));
            ORIGINAL.set(Some(std::mem::transmute::<Imp, Terminate>(original)));
        }
    }
}
