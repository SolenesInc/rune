//! What AVPlayer's completion handlers say about the last jump.

use super::Shared;
use crate::lock::lock;
use rune_core::machine::{Attempt, Seq};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Stands {
    #[default]
    Untold,
    OnTheWay,
    Arrived,
}

#[derive(Default)]
pub(super) struct Jumps {
    pub(super) stands: Stands,
    asked: Seq,
}

impl Jumps {
    pub(super) fn start(&mut self) -> Attempt {
        self.stands = Stands::OnTheWay;
        self.asked.next()
    }

    /// The player moves another way now, so the last jump's answer no longer counts.
    pub(super) fn forget(&mut self) {
        self.asked.next();
        self.stands = Stands::Untold;
    }
}

/// Main thread: the player finished the jump, or something cut it short. Either way it moves no
/// further, and the windows pull the picture from where it stands.
pub(super) fn jump_done(shared: &Arc<Shared>, jump: Attempt) {
    {
        let mut native = lock(&shared.native);
        let Some(player) = &mut native.player else { return };
        if player.jumps.asked.current() != jump {
            return;
        }
        player.jumps.stands = Stands::Arrived;
    }
    shared.wake_windows();
}
