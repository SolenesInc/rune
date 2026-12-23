//! Fork (FORK.md): focus that moves by `Tx::focus` or the keyboard shows the control and the ring
//! around it through every scroll viewport it sits in, on that frame.
use super::*;

impl RuntimeCore {
    /// Node `i`'s ancestors, up to the `El::anchored` overlay it is or sits in, which is laid out
    /// in the window beside its anchor and doesn't move with the viewports around that.
    pub(super) fn in_flow_ancestors(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(i), |&p| self.tree.node(p).parent().filter(|_| self.tree.node(p).above.is_none())).skip(1)
    }

    /// The nearest vertical scroll viewport whose scrolling moves node `i`.
    pub(super) fn reveal_viewport(&self, i: usize) -> Option<usize> {
        self.in_flow_ancestors(i).find(|&p| self.tree.node(p).scroll.is_some() && self.tree.node(p).scroll_axes.y())
    }

    /// Shows the focused node at `path`: scrolled into its own viewport as any reveal, then the
    /// control that draws its ring, with the ring's reach, into each viewport from there out. One
    /// taller than a viewport and partly in view there leaves that viewport alone, and a finger
    /// that is scrolling keeps every viewport where it holds it.
    pub(super) fn reveal_focused(&mut self, app: &mut dyn AppDriver, path: &str, snaps: bool) {
        if self.pointer.touch_scroll().is_some() { return; }
        let Some(i) = self.tree.find_path(path, |_| true) else { return };
        if self.tree.node(i).input.as_ref().is_some_and(|input| input.reveal_caret_on_focus) { return; }
        let own_viewport = self.reveal_viewport(i);
        if !own_viewport.is_some_and(|v| self.fills_past(i, v)) {
            self.reveal_row(app, &ScrollReveal::into_view(None, path.to_owned()), snaps, &[]);
        }
        let Some(i) = self.tree.find_path(path, |_| true) else { return };
        let (owner, reach) = self.ring_owner(i);
        let owner = self.tree.node(owner).path.clone();
        let mut viewport = own_viewport.map(|v| self.tree.node(v).path.clone());
        while let Some(at) = viewport {
            let nodes = self.tree.find_path(&owner, |_| true).zip(self.tree.find_path(&at, |_| true));
            let Some((o, v)) = nodes else { return };
            self.nudge_into(app, o, v, reach);
            viewport = self.tree.find_path(&at, |_| true).and_then(|v| self.reveal_viewport(v)).map(|v| self.tree.node(v).path.clone());
        }
    }

    /// The outermost control inside node `i`'s viewport that draws a ring while `i` has focus, or
    /// `i` itself, and how far that ring reaches outside its box.
    fn ring_owner(&self, i: usize) -> (usize, f32) {
        let viewport = self.reveal_viewport(i);
        let owner = self.in_flow_ancestors(i)
            .take_while(|&p| Some(p) != viewport)
            .filter(|&p| self.tree.node(p).focus.within && self.tree.node(p).focus.ring.is_some())
            .last()
            .unwrap_or(i);
        let focus = &self.tree.node(owner).focus;
        let reach = focus.ring.filter(|_| !focus.ring_off).map_or(0.0, |r| (r.width + r.offset).max(0.0));
        (owner, reach)
    }

    /// Whether node `i` is taller than viewport `v` and shows in part there.
    fn fills_past(&self, i: usize, v: usize) -> bool {
        let ([_, top, _, height], [_, view_top, _, view_height]) = (self.laid_out_tree(i), self.laid_out_tree(v));
        height > view_height && top < view_top + view_height && top + height > view_top
    }

    /// Scrolls viewport `v` as little as shows node `i` with `reach` around it.
    fn nudge_into(&mut self, app: &mut dyn AppDriver, i: usize, v: usize, reach: f32) {
        if self.tree.node(v).hidden() || self.fills_past(i, v) { return; }
        let ([_, top, _, height], [_, view_top, _, view_height]) = (self.laid_out_tree(i), self.laid_out_tree(v));
        let (view, path) = (self.tree.node(v), &self.tree.node(i).path);
        let cover = self.stuck_cover_for(&view.path, None, path, None).unwrap_or(0.0);
        let margin = f64::from(view.scroll_edges.margin.max(reach));
        let (id, max) = (view.id, snap::clamp_max(self.scroll_overflow(v)));
        let Some(st) = self.scroll.scrolls.get_mut(&id) else { return };
        let laid_top = f64::from(top - view_top) - cover + st.offset;
        let to = edge::reveal(st.offset, laid_top, f64::from(height), f64::from(view_height) - cover, margin).clamp(0.0, max);
        if (to - st.offset).abs() <= 0.5 { return; }
        st.max = max;
        st.halt();
        st.drop_slack_away_from_end(to);
        st.offset = to;
        st.moved();
        st.note_source(crate::ScrollSource::Programmatic);
        if self.virtual_window_changed() {
            self.commit_virtual_scroll(app, &Tx { commit: Commit::Instant, ..Tx::default() });
        }
    }
}
