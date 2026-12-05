use super::El;

impl El {
    /// Re-runs this element's [`shape_with`](Self::shape_with) or [`canvas_with`](crate::canvas_with)
    /// builder at the next paint whenever the bound value changes, without rebuilding the view:
    /// a drawing kept outside the view repaints alone, and nothing else in the window commits.
    pub fn live_redraw(mut self, value: impl Into<crate::live::Binding<f32>>) -> Self {
        self.bind_live(crate::live::Bound::new(value, crate::live::Property::Redraw));
        self
    }
}
