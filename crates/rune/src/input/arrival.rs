//! Input a program feeds a `Runtime` itself, stamped with when it arrived from the platform.

use super::time::{Scope, scope};

/// Holds an arrival from [`input_arrived`] until dropped, then restores the one before it.
#[must_use]
pub struct InputArrival {
    _scope: Scope,
}

/// Feeds the input a program hands a `Runtime` itself (`Runtime::key` and kin) as input that
/// arrived from the platform `ago` before now, until the returned guard drops: its handlers see
/// that moment as `Tx::input_time`, as a window's handlers see the platform's event time. For
/// headless runs and tests of what an app does with an input's age.
pub fn input_arrived(ago: std::time::Duration) -> InputArrival {
    let now = crate::time::now();
    InputArrival { _scope: scope(Some(now.checked_sub(ago).unwrap_or(now))) }
}

#[cfg(test)]
#[path = "fork_arrival_tests.rs"]
mod fork_tests;
