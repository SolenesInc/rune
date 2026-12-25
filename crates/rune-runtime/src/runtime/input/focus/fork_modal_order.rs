//! Which of several modals is on top before a paint has ordered them all.
use super::*;

/// Ranks `modals` by where they stand in the tree, later on top, unless the last paint order
/// ranked every one of them. A node's slot does not say: a modal that mounts into a freed slot
/// has a lower one than the modal it covers.
pub(super) fn rank_unpainted(tree: &types::TreeState, modals: &[(usize, Option<usize>)], ranks: &mut HashMap<usize, usize>) {
    if modals.len() < 2 || modals.iter().all(|(i, _)| ranks.get(i).is_some_and(|&rank| rank != usize::MAX)) {
        return;
    }
    ranks.clear();
    ranks.extend(modals.iter().map(|&(i, _)| (i, usize::MAX)));
    for (rank, (i, _)) in tree.walk_nodes().enumerate() {
        if let Some(slot) = ranks.get_mut(&i) { *slot = rank; }
    }
}
