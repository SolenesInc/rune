//! What another framework's event loop nested in this one needs of the app's delegate: a quit
//! that framework posts must not end the app before its loop has returned.
use std::cell::Cell;

use super::MainThreadMarker;
use super::app::RuneApplicationDelegate;

thread_local! {
    static WILL_TERMINATE_IGNORED: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn will_terminate_ignored() -> bool { WILL_TERMINATE_IGNORED.get() }

pub(crate) fn set_will_terminate_ignored(ignored: bool) -> bool { WILL_TERMINATE_IGNORED.replace(ignored) }

pub(crate) fn exit_as_terminating() {
    if let Some(del) = MainThreadMarker::new().and_then(RuneApplicationDelegate::get) {
        del.exit_as_terminating();
    }
}
