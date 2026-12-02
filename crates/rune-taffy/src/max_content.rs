use taffy::geometry::{Line, Size};
use taffy::style::AvailableSpace;
use taffy::tree::{LayoutInput, LayoutOutput, LayoutPartialTree, RequestedAxis, RunMode, SizingMode};

use crate::store::{LayoutStore, SlotId};
use crate::style::CompactStyle;
use crate::view::LayoutStoreView;

impl LayoutStore {
    /// The border-box width `root` takes laid out on its own at max-content: a size-only pass
    /// that places no box, whose sizes stay in the layout cache for the next full layout.
    pub fn max_content_width<F>(&mut self, root: SlotId, measure_leaf: F) -> f32
    where
        F: FnMut(LayoutInput, Option<usize>, &CompactStyle) -> LayoutOutput,
    {
        let mut view = LayoutStoreView {
            store: self,
            measure_leaf,
            in_whole_rows_col: false,
            container_ctx: None,
        };
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Horizontal,
            known_dimensions: Size::NONE,
            known_dimensions_are_definite: Size { width: true, height: true },
            parent_size: Size::NONE,
            available_space: Size { width: AvailableSpace::MaxContent, height: AvailableSpace::MaxContent },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        view.compute_child_layout(root.to_taffy(), input).size.width
    }
}
