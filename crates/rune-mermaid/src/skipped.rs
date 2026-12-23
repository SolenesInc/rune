//! The statements a drawn diagram leaves out, for an app that says what a drawing is missing.

use std::cell::RefCell;

thread_local! {
    /// Every statement skipped while [`skipped`] parses, in order.
    static ALL: RefCell<Option<Vec<String>>> = const { RefCell::new(None) };
}

/// A diagram parser skipped `stmt`, which has something in it.
pub(crate) fn note(stmt: &str) {
    ALL.with_borrow_mut(|all| {
        if let Some(all) = all {
            all.push(stmt.to_owned());
        }
    });
}

/// The statements a diagram in `src` leaves out because it cannot read them, in order, so an
/// app can say what the drawing is missing. Empty when every statement reads, or when `src`
/// does not draw at all ([`supported`](crate::supported) is false).
pub fn skipped(src: &str) -> Vec<String> {
    ALL.set(Some(Vec::new()));
    let drawn = crate::parse(src).is_some();
    let all = ALL.take().unwrap_or_default();
    if drawn { all } else { Vec::new() }
}
