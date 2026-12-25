//! An app's name for the input it sends itself, so a handler can tell it from the person's.
//!
//! `Tx::point_in`, `Tx::press_in` and `Tx::drag_in` called while a [`scope`] is held reach their
//! handlers with that scope's tag as [`current`]. All other input has none. A handler that leaves
//! work for later carries the tag itself, and holds a [`scope`] of it when the work runs.

#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

crate::tls::thread_local! {
    static CURRENT: RefCell<Option<Rc<str>>> = const { RefCell::new(None) };
}

/// The tag of the input being handled on this thread: `None` for input that carries none.
pub fn current() -> Option<Rc<str>> {
    CURRENT.with(|c| c.borrow().clone())
}

/// Holds a tag until dropped, then restores the one before it.
#[must_use]
pub struct Scope(Option<Rc<str>>);

/// Names what is sent and run on this thread `tag` until the scope is dropped.
pub fn scope(tag: Option<Rc<str>>) -> Scope {
    Scope(CURRENT.with(|c| c.replace(tag)))
}

impl Drop for Scope {
    fn drop(&mut self) {
        CURRENT.with(|c| c.replace(self.0.take()));
    }
}
