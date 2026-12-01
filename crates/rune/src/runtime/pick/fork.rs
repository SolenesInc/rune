//! Picks in a frame whose tree a commit replaced after the last paint, as when a poll's rows
//! land before a press's handler runs (upstream `56e0306df`): they answer for the frame the window
//! showed, each painted element read at its paint index and named by its index in the new tree.
use super::*;

pub(super) struct PaintedFrame<'a> {
    rt: &'a RuntimeCore,
    painted: HashMap<NodeId, usize>,
}

impl RuntimeCore {
    pub(super) fn painted_frame(&self) -> Option<PaintedFrame<'_>> {
        if self.tree.built || self.tree.built_matches() {
            return None;
        }
        let painted = self
            .tree
            .built_ids
            .iter()
            .enumerate()
            .map(|(p, &id)| (id, p))
            .collect();
        Some(PaintedFrame { rt: self, painted })
    }
}

impl PaintedFrame<'_> {
    pub(super) fn element_at_within(
        &self,
        within: Option<&str>,
        x: f32,
        y: f32,
        pick: Pick,
    ) -> Option<Picked> {
        self.hits_within(within, x, y, pick)
            .first()
            .map(|&(i, p)| self.picked(i, p, x, y))
    }

    pub(super) fn elements_at_within(
        &self,
        within: Option<&str>,
        x: f32,
        y: f32,
        pick: Pick,
    ) -> Vec<Picked> {
        self.hits_within(within, x, y, pick)
            .into_iter()
            .map(|(i, p)| self.picked(i, p, x, y))
            .collect()
    }

    pub(super) fn contains_with(&self, key: &str, x: f32, y: f32, pick: Pick) -> bool {
        let tree = &self.rt.tree;
        tree.index_of_path(key)
            .or_else(|| tree.selects_index(key))
            .is_some_and(|i| self.pickable(i, x, y, pick))
    }

    fn painted_index(&self, i: usize) -> Option<usize> {
        let p = *self.painted.get(&self.rt.tree.nodes[i].id)?;
        (p < self.rt.paint.drawn.len()).then_some(p)
    }

    fn hits_within(&self, within: Option<&str>, x: f32, y: f32, pick: Pick) -> Vec<(usize, usize)> {
        let rt = self.rt;
        let scope = match within {
            Some(key) => match rt.tree.selects_index(key) {
                Some(i) => Some(i),
                None => return Vec::new(),
            },
            None => None,
        };
        let in_scope = |i: usize| scope.is_none_or(|scope| rt.tree.is_descendant(i, scope));
        if pick.interactive || pick.drop_targets {
            let resolve = |id: NodeId| {
                let i = *rt.tree.node_index.get(&id)?;
                (self.painted_index(i).is_some()
                    && !rt.subtree_exiting(i)
                    && rt.allowed(i)
                    && in_scope(i))
                .then_some(i)
            };
            let mut indices = Vec::new();
            rt.hit.collect_hits(
                pick.interactive,
                pick.drop_targets,
                |id, r| rt.hit_contains(id, r, x, y),
                resolve,
                &mut indices,
            );
            return indices
                .into_iter()
                .filter_map(|i| Some((i, self.painted_index(i)?)))
                .collect();
        }
        let order = rt.paint.layer_paint_order();
        let at = |k: usize| if order.is_empty() { k } else { order[k] };
        let count = if order.is_empty() {
            rt.tree.nodes.len()
        } else {
            order.len()
        };
        (0..count)
            .rev()
            .map(at)
            .filter(|&i| in_scope(i))
            .filter_map(|i| Some((i, self.painted_index(i)?)))
            .filter(|&(i, p)| self.drawn_at(i, p, x, y, pick))
            .collect()
    }

    fn pickable(&self, i: usize, x: f32, y: f32, pick: Pick) -> bool {
        let rt = self.rt;
        let Some(p) = self.painted_index(i) else {
            return false;
        };
        if pick.interactive || pick.drop_targets {
            if rt.subtree_exiting(i) || !rt.allowed(i) {
                return false;
            }
            let id = rt.tree.nodes[i].id;
            let in_hits = pick.interactive
                && rt
                    .hit
                    .hits()
                    .iter()
                    .any(|&(hid, r)| hid == id && rt.hit_contains(hid, r, x, y));
            let in_drops = pick.drop_targets
                && rt
                    .hit
                    .drop_hits()
                    .iter()
                    .any(|&(hid, r, _)| hid == id && rt.hit_contains(hid, r, x, y));
            return in_hits || in_drops;
        }
        self.drawn_at(i, p, x, y, pick)
    }

    fn drawn_at(&self, i: usize, p: usize, x: f32, y: f32, pick: Pick) -> bool {
        let rt = self.rt;
        let painted_parent = rt.tree.nodes[i]
            .parent
            .and_then(|parent| self.painted_index(parent));
        rt.paint
            .inh_scratch
            .get(p)
            .is_some_and(|h| pick.transparent || h.opacity > 0.0)
            && !rt.subtree_exiting(i)
            && rt.node_contains_under(p, painted_parent, x, y)
    }

    fn picked(&self, i: usize, p: usize, x: f32, y: f32) -> Picked {
        let rt = self.rt;
        let node = &rt.tree.nodes[i];
        Picked {
            path: node.path.clone(),
            key: node.key.clone(),
            rect: rt.paint.drawn[p],
            local: rt.to_local(p, x, y),
            data: rt.data_path(i),
        }
    }
}
