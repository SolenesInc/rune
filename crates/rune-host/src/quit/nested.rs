//! Deferring macOS process termination while another framework's event loop runs nested inside
//! Rune's ([`nested_loop`]).

/// Runs another framework's event loop (such as an embedded Chromium/CEF message loop) nested
/// inside Rune's own.
///
/// On macOS, while `run` executes on the main thread:
/// - A quit via `terminate:` (app menu, Dock, or quit Apple Event) marks [`quitting`](super::quitting)
///   `true` without ending the process so the embedded framework can exit its loop and shut down
///   inside `run`. `App::on_quit_request` hooks are **not** asked while `run` is active.
/// - At logout, restart, or shutdown ([`QuitReason::SessionEnd`](super::QuitReason::SessionEnd)),
///   the quit Apple Event is also suspended, so macOS waits for the process to end instead of
///   hearing that the app cancelled.
/// - `applicationWillTerminate:` (including notifications posted directly by the embedded
///   framework) marks [`quitting`](super::quitting) `true` and defers `LoopExiting` until `run`
///   returns.
/// - Once the outermost `run` returns normally while a quit is under way, Rune finishes the quit
///   synchronously (running `App::on_quit` and the [`fast_exit`](super::fast_exit) callback once,
///   without turning the main run loop again; under [`orderly_exit`](super::orderly_exit), stopping
///   `NSApplication`). Call `nested_loop` outside an active Rune event handler (for example from a
///   scheduled main-run-loop block) so `LoopExiting` can be delivered synchronously on return.
/// - If `run` returns with no quit under way, the app continues normally.
///
/// On non-macOS platforms (and off the macOS main thread), this simply calls `run()`.
pub fn nested_loop(run: impl FnOnce()) {
    #[cfg(target_os = "macos")]
    {
        mac::run_nested(run);
    }
    #[cfg(not(target_os = "macos"))]
    {
        run();
    }
}

#[cfg(target_os = "macos")]
pub(super) fn on_should_terminate(reason: super::QuitReason) -> Option<usize> {
    mac::on_should_terminate(reason)
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::Cell;
    use std::ffi::c_void;

    use rune_objc::foundation::NSThread;
    use rune_objc::{AnyObject, class, msg_send};

    use super::super::{After, Event, QuitReason, quitting, send};

    /// `NSTerminateCancel`.
    const TERMINATE_CANCEL: usize = 0;

    thread_local! {
        static DEPTH: Cell<usize> = const { Cell::new(0) };
        static DEFERRED_WILL_TERMINATE: Cell<bool> = const { Cell::new(false) };
    }

    struct DepthGuard;

    impl Drop for DepthGuard {
        fn drop(&mut self) {
            let next = DEPTH.get().saturating_sub(1);
            DEPTH.set(next);
            if next == 0 {
                winit::platform::macos::set_will_terminate_defer_handler(None);
            }
        }
    }

    fn on_will_terminate() -> bool {
        if DEPTH.get() == 0 {
            return false;
        }
        DEFERRED_WILL_TERMINATE.set(true);
        let _ = send(Event::Start {
            ending: false,
            after: After::Exit,
            reason: QuitReason::User,
        });
        true
    }

    /// Leaves the current quit Apple Event unanswered when AppKit's handler returns. A started
    /// quit is never taken back on macOS, so the process ends without resuming the event.
    #[allow(unsafe_code)]
    fn suspend_quit_event() {
        // SAFETY: called on the main thread inside `applicationShouldTerminate:`; both are standard
        // Foundation selectors, and the returned suspension ID is an opaque pointer.
        unsafe {
            let manager: *mut AnyObject =
                msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
            let _suspension: *mut c_void = msg_send![manager, suspendCurrentAppleEvent];
        }
    }

    /// Answers `NSTerminateCancel`, which returns from `terminate:` at once. `NSTerminateLater`
    /// would keep AppKit waiting in `NSModalPanelRunLoopMode` above the nested loop on the stack,
    /// so that loop could never return to send the reply.
    pub(super) fn on_should_terminate(reason: QuitReason) -> Option<usize> {
        if DEPTH.get() == 0 {
            return None;
        }
        let _ = send(Event::Start {
            ending: false,
            after: After::Exit,
            reason,
        });
        if reason.is_session_end() {
            suspend_quit_event();
        }
        Some(TERMINATE_CANCEL)
    }

    pub(super) fn run_nested(run: impl FnOnce()) {
        if !NSThread::is_main_thread() {
            run();
            return;
        }
        let prev = DEPTH.get();
        DEPTH.set(prev + 1);
        if prev == 0 {
            winit::platform::macos::set_will_terminate_defer_handler(Some(on_will_terminate));
        }
        let guard = DepthGuard;
        run();
        drop(guard);

        if DEPTH.get() != 0 {
            return;
        }
        let deferred = DEFERRED_WILL_TERMINATE.replace(false);
        if !(deferred || quitting()) {
            return;
        }
        winit::platform::macos::trigger_internal_exit();
        if let Some(app) = crate::platform::macos::appearance::existing_shared_app() {
            app.stop(None);
        }
    }
}
