//! Reads that name an element answer from the frame that drew the tree they look it up in.
use super::*;
use crate::el::PickRead;

impl RuntimeCore {
    /// Splits `reads` into those that answer now and those that wait for the next frame, which
    /// answers them ahead of its input. After a commit that moved nodes and before it is drawn,
    /// per-node paint data still sits at the indices of the tree it was built from, so a read
    /// that finds its element in the new tree waits; layout reads and point picks
    /// ([`Self::painted_frame`]) answer now.
    pub(super) fn split_unpainted_reads(&self, reads: Vec<PickRead>) -> (Vec<PickRead>, Vec<PickRead>) {
        if self.tree.built || self.tree.built_matches() { return (reads, Vec::new()); }
        reads.into_iter().partition(|r| !matches!(r, PickRead::Keyed { .. } | PickRead::Elements { .. } | PickRead::Presented { .. } | PickRead::Links { .. }))
    }
}
