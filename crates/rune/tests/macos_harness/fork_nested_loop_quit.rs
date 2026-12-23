//! `rune::nested_loop`: another framework's event loop nested in the app's (as Chromium's
//! `CefRunMessageLoop` is) returns before the app ends, whether AppKit's `terminate:` or the app's
//! own quit ends it, and though it calls `terminate:` and posts `applicationWillTerminate:` as it
//! quits, as Chromium does. Once it returns, the quit ends the app without the run loop turning
//! again, so what the framework left on the run loop never runs. Spawns windowless accessory
//! children, as `macos_quit_request` does.

#![allow(unsafe_code)]

pub fn main() { mac::main(); }

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::Cell;
    use std::ffi::c_void;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Command;
    use std::time::Duration;

    use rune::{App, AppSpec, el};
    use rune_objc::app_kit::NSApplication;
    use rune_objc::foundation::NSThread;
    use rune_objc::{AnyObject, RcBlock, Retained, class, msg_send};

    const CASE: &str = "RUNE_NESTED_LOOP_CASE";
    /// `NSEventMaskAny`.
    const ANY_EVENT: u64 = u64::MAX;

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        static kCFRunLoopDefaultMode: *const c_void;
        fn CFRunLoopGetMain() -> *mut c_void;
        fn CFRunLoopPerformBlock(rl: *mut c_void, mode: *const c_void, block: *const c_void);
        fn CFRunLoopWakeUp(rl: *mut c_void);
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "CoreGraphics", kind = "framework")]
    unsafe extern "C" {
        fn CGSessionCopyCurrentDictionary() -> *const c_void;
    }

    #[link(name = "AppKit", kind = "framework")]
    unsafe extern "C" {
        static NSApplicationWillTerminateNotification: *const AnyObject;
        static NSDefaultRunLoopMode: *const AnyObject;
    }

    fn window_server_session() -> bool {
        // SAFETY: a Copy-rule CF function; a non-null result is released exactly once.
        unsafe {
            let session = CGSessionCopyCurrentDictionary();
            if session.is_null() {
                return false;
            }
            CFRelease(session);
        }
        true
    }

    fn on_default_mode(f: impl FnOnce() + 'static) {
        let f = Cell::new(Some(f));
        let block = RcBlock::new(move || {
            if let Some(f) = f.take() {
                f();
            }
        });
        // SAFETY: main-thread CoreFoundation calls; CFRunLoopPerformBlock copies the block.
        unsafe {
            let rl = CFRunLoopGetMain();
            CFRunLoopPerformBlock(rl, kCFRunLoopDefaultMode, block.as_raw());
            CFRunLoopWakeUp(rl);
        }
    }

    fn shared_app() -> Retained<NSApplication> {
        assert!(NSThread::is_main_thread(), "main thread");
        // SAFETY: checked above to run on the main thread.
        unsafe { NSApplication::shared_application() }
    }

    fn terminate() {
        // SAFETY: main-thread AppKit call: a real -[NSApplication terminate:nil].
        unsafe {
            let nil: *mut AnyObject = std::ptr::null_mut();
            let _: () = msg_send![shared_app().as_objc_ptr(), terminate: nil];
        }
    }

    /// Chromium's own loop while the app's runs: its own `nextEventMatchingMask:` turns until its
    /// quit, which calls `terminate:` when `terminates`, as Chrome's does, posts
    /// `applicationWillTerminate:` and leaves work on the run loop before the loop returns.
    fn chromium_like_loop(terminates: bool) {
        let app = shared_app();
        while !rune::quitting() {
            // SAFETY: main-thread AppKit calls on the shared application; the date and mode are
            // live Foundation objects, and a returned event is sent on as AppKit's loop does.
            unsafe {
                let until: *mut AnyObject = msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: 0.05f64];
                let event: *mut AnyObject = msg_send![app.as_objc_ptr(), nextEventMatchingMask: ANY_EVENT, untilDate: until, inMode: NSDefaultRunLoopMode, dequeue: true];
                if !event.is_null() {
                    let _: () = msg_send![app.as_objc_ptr(), sendEvent: event];
                }
            }
        }
        if terminates {
            terminate();
        }
        // SAFETY: main-thread Foundation calls posting AppKit's notification for the shared app.
        unsafe {
            let center: *mut AnyObject = msg_send![class!(NSNotificationCenter), defaultCenter];
            let _: () = msg_send![center, postNotificationName: NSApplicationWillTerminateNotification, object: app.as_objc_ptr()];
        }
        eprintln!("WILL_TERMINATE_POSTED");
        on_default_mode(|| eprintln!("LEFTOVER_RAN"));
    }

    fn last() { eprintln!("LAST"); }

    fn child(start: impl FnOnce(rune::AppHandle<()>) + Send + 'static) {
        rune::fast_exit(last);
        let app = App::new(AppSpec::new("nested-loop", (120.0, 80.0), || (), |_, _| el()))
            .args(Vec::<String>::new())
            .accessory()
            .windowless()
            .on_quit(|_, _| eprintln!("QUIT_RAN"));
        let handle = app.handle();
        let mut start = Some((start, handle.clone()));
        handle.update(move |_, _| {
            if let Some((start, handle)) = start.take() {
                on_default_mode(move || start(handle));
            }
        });
        app.run();
    }

    fn case_terminate_in_nested_loop() {
        child(|_| {
            rune::nested_loop(|| {
                on_default_mode(|| {
                    terminate();
                    eprintln!("TERMINATE_RETURNED");
                });
                chromium_like_loop(true);
                eprintln!("NESTED_RETURNED");
            });
            eprintln!("AFTER_NESTED");
        });
    }

    fn case_quit_in_nested_loop() {
        child(|handle| {
            rune::nested_loop(|| {
                handle.quit();
                chromium_like_loop(false);
                eprintln!("NESTED_RETURNED");
            });
            eprintln!("AFTER_NESTED");
        });
    }

    fn case_terminate_after_nested_loop() {
        child(|_| {
            rune::nested_loop(|| eprintln!("NESTED_RETURNED"));
            terminate();
            eprintln!("TERMINATE_RETURNED");
        });
    }

    pub fn main() {
        if std::env::var_os(CASE).is_some() {
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(15));
                eprintln!("fork_nested_loop_quit: child timed out");
                std::process::exit(99);
            });
        }
        match rune::env::var(CASE).as_deref() {
            Some("terminate_in_nested_loop") => case_terminate_in_nested_loop(),
            Some("quit_in_nested_loop") => case_quit_in_nested_loop(),
            Some("terminate_after_nested_loop") => case_terminate_after_nested_loop(),
            _ => parent(),
        }
    }

    fn run_child(case: &str) -> String {
        let out = Command::new(std::env::current_exe().expect("current_exe"))
            .env_remove("RUNE_HARNESS_SUITE")
            .env(CASE, case)
            .env("RUST_BACKTRACE", "0")
            .output()
            .expect("spawn child");
        let log = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        println!("--- {case}: {:?}\n{log}", out.status);
        assert_eq!(out.status.signal(), None, "{case} aborted with a signal:\n{log}");
        assert!(out.status.success(), "{case} failed: {:?}\n{log}", out.status);
        log
    }

    fn markers(log: &str) -> Vec<&str> {
        log.lines()
            .filter(|line| {
                ["TERMINATE_RETURNED", "WILL_TERMINATE_POSTED", "NESTED_RETURNED", "AFTER_NESTED", "LEFTOVER_RAN", "QUIT_RAN", "LAST"]
                    .contains(line)
            })
            .collect()
    }

    fn parent() {
        if !window_server_session() {
            println!("fork_nested_loop_quit: skipped, no window server session (no one is logged in to this Mac)");
            return;
        }
        for (case, order) in [
            ("terminate_in_nested_loop", &["TERMINATE_RETURNED", "WILL_TERMINATE_POSTED", "NESTED_RETURNED", "QUIT_RAN", "LAST"][..]),
            ("quit_in_nested_loop", &["WILL_TERMINATE_POSTED", "NESTED_RETURNED", "QUIT_RAN", "LAST"][..]),
            ("terminate_after_nested_loop", &["NESTED_RETURNED", "QUIT_RAN", "LAST"][..]),
        ] {
            let log = run_child(case);
            assert_eq!(markers(&log), order, "{case}: the steps in another order:\n{log}");
        }
        println!("fork_nested_loop_quit: ok");
    }
}