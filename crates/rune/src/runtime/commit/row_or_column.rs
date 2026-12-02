use super::*;
use super::text_layout::{compute_layout_with_trailing, measure_leaf};

/// The `aspect_fit` nodes and the `row_or_column` nodes, by index, read from each node's cold
/// part in one walk after the commit's first layout, as the walk for `aspect_fit` alone did.
pub(super) fn refitted(nodes: &[Node]) -> (Vec<usize>, Vec<usize>) {
    let (mut fits, mut rows) = (Vec::new(), Vec::new());
    for (i, n) in nodes.iter().enumerate() {
        let Some(c) = n.cold.get() else { continue };
        if c.aspect_fit.is_some() { fits.push(i); }
        if c.row_or_column.is_some() { rows.push(i); }
    }
    (fits, rows)
}

/// Each `row_or_column` node, by index, with the width its children take in a row at their
/// natural widths: its max-content width from the row style it was built with, measured
/// without placing anything. A node inside another stays a row.
pub(super) fn natural_rows(taffy: &mut LayoutEngine, nodes: &[Node], text: &mut TextSystem, scale: f32, flagged: Vec<usize>, trailing_sizes: &[(usize, [f32; 2])]) -> Vec<(usize, f32)> {
    let mut rows = Vec::new();
    for i in flagged {
        let n = &nodes[i];
        restore_row(taffy, nodes, i);
        let nested = std::iter::successors(n.parent, |&p| nodes[p].parent).any(|p| nodes[p].row_or_column.is_some());
        debug_assert!(!nested, "a row_or_column element inside another lays out as a row: {}", n.path);
        if nested { continue; }
        rows.push((i, taffy.max_content_width(n.taffy, measure_leaf(nodes, text, scale, trailing_sizes))));
    }
    rows
}

/// Lays the tree out with every `row_or_column` node decided against the width this pass gives
/// it: each starts as the row it was built as, and one laid narrower than its natural row is
/// laid out again as a column. Every pass of a commit decides afresh, so room a scroll bar or an
/// anchored overlay takes after the first pass is room the decision sees.
pub(super) fn lay_out(
    taffy: &mut LayoutEngine,
    root: SlotId,
    room: Size<AvailableSpace>,
    nodes: &[Node],
    text: &mut TextSystem,
    scale: f32,
    natural_rows: &[(usize, f32)],
    trailing_sizes: &[(usize, [f32; 2])],
) {
    for &(i, _) in natural_rows {
        restore_row(taffy, nodes, i);
    }
    compute_layout_with_trailing(taffy, root, room, nodes, text, scale, trailing_sizes);
    if stack_cut_rows(taffy, nodes, natural_rows) {
        compute_layout_with_trailing(taffy, root, room, nodes, text, scale, trailing_sizes);
    }
}

/// Gives `row_or_column` node `i` back the row style it was built with, where a pass left it a
/// column.
fn restore_row(taffy: &mut LayoutEngine, nodes: &[Node], i: usize) {
    let n = &nodes[i];
    let Some(row) = n.row_or_column.as_deref() else { return };
    if taffy.style(n.taffy) != row {
        taffy.set_style_and_mark_ancestors(
            n.taffy,
            row.clone(),
            std::iter::successors(n.parent, |&p| nodes[p].parent).map(|p| nodes[p].taffy),
        );
    }
}

/// Turns each `row_or_column` node the layout gave less than its natural row into a column of
/// children as wide as it; true when one turned, so the commit lays out again.
fn stack_cut_rows(taffy: &mut LayoutEngine, nodes: &[Node], natural_rows: &[(usize, f32)]) -> bool {
    let mut stacked = false;
    for &(i, natural) in natural_rows {
        let n = &nodes[i];
        if taffy.box_layout(n.taffy).w + ROW_SLACK >= natural { continue; }
        let mut column = taffy.style(n.taffy).clone();
        column.set_flex_direction(FlexDirection::Column);
        column.set_align_items(AlignItems::STRETCH);
        taffy.set_style_and_mark_ancestors(
            n.taffy,
            column,
            std::iter::successors(n.parent, |&p| nodes[p].parent).map(|p| nodes[p].taffy),
        );
        stacked = true;
    }
    stacked
}

/// How much narrower than its natural row a laid row may come out from float sums alone, far
/// under the quarter point a device pixel takes on a 2x display.
const ROW_SLACK: f32 = 0.01;
