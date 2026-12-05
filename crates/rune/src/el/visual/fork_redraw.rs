impl super::Visual {
    /// Forgets the shape the builder made, so the next paint builds it again.
    pub(crate) fn redraw_shape(&self) {
        if let Some(builder) = self.cold.get().and_then(|c| c.shape_builder.as_ref()) {
            builder.cached.borrow_mut().take();
        }
    }
}
