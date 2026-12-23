//! A jump the native player reports on: it ends on a picture from the new place, and is given up
//! only once the player has arrived there, has the bytes, and shows none.

use super::{Control, Settle, Stage};
use rune_core::time::Instant;

/// Where the native player's last jump stands, as far as it says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::video) enum Jump {
    /// The player doesn't say, or its last move was no jump.
    #[default]
    Untold,
    /// Not there yet: the frames that come are from the old place.
    OnTheWay,
    /// There, at `at`. `starved`: with no bytes to make its picture from yet.
    Arrived { at: f64, starved: bool },
}

/// The picture at `shown` covers `at`, or is its neighbour.
fn shows(c: &Control, shown: f64, at: f64) -> bool {
    c.meta.is_some_and(|meta| (shown - at).abs() <= meta.frame_step())
}

/// A frame came before the player said that it arrived. It is from the old place, unless it is the
/// picture the jump asked for, which can come first.
pub(super) fn framed_on_the_way(c: &mut Control, at: f64) {
    let Stage::Ready { settle: Settle::Seeking { to, .. }, .. } = c.stage else { return };
    if shows(c, at, to) && let Stage::Ready { settle, .. } = &mut c.stage {
        *settle = Settle::Still;
    }
}

pub(super) fn jump_reported(c: &mut Control, jump: Jump, now: Instant) {
    let Stage::Ready { settle: Settle::Seeking { to, .. }, shown, .. } = c.stage else { return };
    let settled = match jump {
        Jump::Untold => return,
        Jump::Arrived { at, .. } if shown.is_some_and(|shown| shows(c, shown, at)) => Settle::Still,
        Jump::OnTheWay | Jump::Arrived { starved: true, .. } => Settle::Seeking { since: now, to },
        Jump::Arrived { .. } => return,
    };
    if let Stage::Ready { settle, .. } = &mut c.stage {
        *settle = settled;
    }
}
