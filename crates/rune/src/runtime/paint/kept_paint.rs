//! A frame at rest whose window paints as it did keeps the last frame's paint: an app's own
//! drawing, such as a terminal's cells, then costs no walk of the element tree, however many
//! elements are mounted. A checked runtime paints each kept frame anyway and fails when it
//! differs: Rune's own tests always, an app's tests through `Runtime::check_kept_paint`, and
//! debug builds with `RUNE_KEPT_PAINT_CHECK=1`.

use super::*;

/// The last paint, what it was built from (`paint_inputs`), and whether it repeated the paint
/// before it from the same inputs: state that settles a frame after a change has settled.
pub(crate) struct LastPaint {
    inputs: Option<(u64, u64)>,
    /// The `paint_state_hash` the last build painted from, so a paint reads the selection once.
    pub(in crate::runtime) built_state: u64,
    instances: Vec<Instance>,
    repeated: bool,
    pub(in crate::runtime) checked: bool,
}

impl Default for LastPaint {
    fn default() -> Self {
        let asked = cfg!(debug_assertions) && rune_core::env::var("RUNE_KEPT_PAINT_CHECK").is_some_and(|v| v != "0");
        LastPaint { inputs: None, built_state: 0, instances: Vec::new(), repeated: false, checked: cfg!(test) || asked }
    }
}

impl LastPaint {
    pub(in crate::runtime) fn follow(&mut self, inputs: (u64, u64), instances: &[Instance]) {
        self.repeated = self.inputs == Some(inputs) && same(&self.instances, instances);
        self.inputs = Some(inputs);
        self.instances.clear();
        self.instances.extend_from_slice(instances);
    }
}

fn same(a: &[Instance], b: &[Instance]) -> bool {
    bytemuck::cast_slice::<_, u8>(a) == bytemuck::cast_slice::<_, u8>(b)
}

pub(in crate::runtime) fn check(kept: &[Instance], painted: &[Instance], animating: bool, ime: (Option<[f32; 4]>, Option<[f32; 4]>)) {
    assert_eq!(ime.0, ime.1, "rune: a frame kept its paint, but placed the input method's area apart from where painting it does");
    if same(kept, painted) && !animating { return; }
    let first = kept.iter().zip(painted).position(|(a, b)| bytemuck::bytes_of(a) != bytemuck::bytes_of(b));
    panic!(
        "rune: a frame kept its paint, but painting it moves ({animating}) or draws {} instances where it kept {}, first differing at {first:?}",
        painted.len(),
        kept.len(),
    );
}

impl RuntimeCore {
    /// The last frame came to rest on a paint that repeated the one before it: nothing moves,
    /// and no delayed start, tooltip, held hover, fling or lifted finger's coast waits for a frame.
    pub(in crate::runtime) fn rested(&self) -> bool {
        self.paint.last.repeated && !self.animating && self.motion.loop_wake().is_none() && !self.commit.dirty && !self.commit.relayout
            && !self.tooltip_unsettled() && !self.pointer.hover_held() && !self.scroll.scrolls.values().any(ScrollState::owes_motion)
            && !matches!(self.pointer.touch_scroll(), Some(scroll_touch::TouchScroll::Coasting { .. }))
    }

    /// Nothing the last paint was built from changed: no commit, no state outside commits that
    /// paints (`paint_state_hash`), nothing hover follows (the pointer and what it holds), not
    /// the page's scroll, and not the tooltip, which a wheel dismisses at once.
    pub(in crate::runtime) fn paints_as_before(&self) -> bool {
        self.paint.last.inputs == Some(self.paint_inputs(self.paint_state_hash(&self.selection_ranges(), &self.mark_ranges())))
    }

    /// What a paint under `paint_state` (`paint_state_hash`) is built from.
    pub(in crate::runtime) fn paint_inputs(&self, paint_state: u64) -> (u64, u64) {
        use std::hash::{Hash, Hasher};
        let mut h = rune_motion::Fx::default();
        h.write_u64(paint_state);
        self.pointer.hash_paint_inputs(&mut h);
        self.host.page.map(|p| [p.scroll, p.top, p.band, p.view].map(f32::to_bits)).hash(&mut h);
        self.help_tooltip().map(|(text, rect)| (text, rect.map(f32::to_bits))).hash(&mut h);
        (self.commit.commit_gen(), h.finish())
    }
}
