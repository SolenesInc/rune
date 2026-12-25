//! The room an [`InlineIcon`] takes, and icons before words that touch.

use super::InlineIcon;
use crate::text::PillChip;

impl InlineIcon {
    /// The most room it takes in a line, in points: its side and its gap, on whole points. For a
    /// width measured before the text is built, as a table's columns are.
    pub fn room(&self) -> f32 {
        (self.size + self.gap).ceil()
    }
}

/// Where the word `start..end` of a new icon ends beside `pills`, or `None` when one of them is in
/// its way. Two icons in one run of letters ("Heron/Ledger", each a link) share it: the first
/// one's word ends where the second one stands.
pub(super) fn word_end(pills: &mut [PillChip], start: u32, end: u32) -> Option<u32> {
    let is_icon = |p: &PillChip| p.bare.as_ref().is_some_and(|b| b.replace.is_none());
    if pills.iter().any(|p| p.start < end && start < p.end && (!is_icon(p) || p.start == start)) {
        return None;
    }
    let mut end = end;
    for p in pills.iter_mut().filter(|p| is_icon(p)) {
        if p.start < start {
            p.end = p.end.min(start);
        } else {
            end = end.min(p.start);
        }
    }
    Some(end)
}
