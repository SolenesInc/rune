//! What `Runtime::links` and `Tx::find_links` report.

/// A text's link ([`El::link`](crate::El::link)) as the last presented frame showed it
/// ([`Runtime::links`](crate::Runtime::links)).
#[derive(Clone, Debug, PartialEq)]
pub struct ShownLink {
    /// What `on_link` reports for it ([`crate::Link::new`]).
    pub id: String,
    /// The boxes of its glyphs, one for each line it wraps onto, as `[x, y, w, h]` in window points
    /// cut to the clips around it. A line a press does not reach has none.
    pub lines: Vec<[f32; 4]>,
    /// The box its ancestors' clips leave its text in the window, as `[x, y, w, h]`.
    pub clip: [f32; 4],
    /// The pointer is on it.
    pub hovered: bool,
    /// It holds the keyboard's focus.
    pub focused: bool,
}
