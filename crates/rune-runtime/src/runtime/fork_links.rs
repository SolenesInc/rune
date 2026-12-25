//! `Runtime::links`: the links the last presented frame showed.
use super::*;
use crate::ShownLink;

impl<S: 'static> Runtime<S> {
    /// The links whose id starts with `prefix` that the last presented frame showed, in the order
    /// their texts are laid out. A line whose middle a press does not reach, since its ancestors
    /// clip it away, a modal layer keeps input from it or something over it takes the press, is
    /// left out. Running handlers can use [`Tx::find_links`] without holding a `Runtime`.
    pub fn links(&self, prefix: &str) -> Vec<ShownLink> { self.core().links(prefix) }
}

impl RuntimeCore {
    /// Runs what a [`Tx::find_links`] asked for, with the modifiers held as the answer arrives.
    #[doc(hidden)] pub fn answer_links(&self, app: &mut dyn AppDriver, tx: &mut Tx, prefix: &str, f: crate::el::tx::fork_find_links::LinksReadFn) {
        let links = self.links(prefix);
        let asked = std::mem::replace(&mut tx.mods, self.kbd.held_mods);
        f(app.states(), links, tx);
        tx.mods = asked;
    }

    /// [`Runtime::links`].
    #[doc(hidden)] pub fn links(&self, prefix: &str) -> Vec<ShownLink> {
        let mut found = Vec::new();
        for (i, n) in self.tree.walk_nodes() {
            let Some(links) = n.text().map(|t| &t.cold.links) else { continue };
            if !links.iter().any(|l| l.id.starts_with(prefix)) || self.subtree_exiting(i) { continue; }
            let c = self.presented_clip_for(i, self.screen_clip_of_parent(n.parent()).map(|v| v / self.env.scale), false);
            let (vw, vh) = self.viewport;
            let clip = [c[0].max(0.0), c[1].max(0.0), c[2].min(vw), c[3].min(vh)];
            let boxes = self.link_boxes(i, self.drawn_box(i));
            let (hovered, _, focused) = self.link_states(i);
            for (k, l) in links.iter().enumerate().filter(|(_, l)| l.id.starts_with(prefix)) {
                let lines: Vec<[f32; 4]> = boxes.iter().filter(|(j, _)| *j == k).filter_map(|(_, r)| {
                    let [x0, y0, x1, y1] = [r[0].max(clip[0]), r[1].max(clip[1]), r[2].min(clip[2]), r[3].min(clip[3])];
                    let reached = || self.top_target((x0 + x1) * 0.5, (y0 + y1) * 0.5) == Some(i);
                    (x1 > x0 && y1 > y0 && reached()).then_some([x0, y0, x1 - x0, y1 - y0])
                }).collect();
                if lines.is_empty() { continue; }
                let clip = [clip[0], clip[1], clip[2] - clip[0], clip[3] - clip[1]];
                found.push(ShownLink { id: l.id.to_string(), lines, clip, hovered: hovered == Some(k), focused: focused == Some(k) });
            }
        }
        found
    }
}
