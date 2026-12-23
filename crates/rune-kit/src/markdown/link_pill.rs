//! Links drawn as pills: an app's own `scheme:id` links, such as a picture or file a message names,
//! in the look [`El::pill`] gives a range of text and a field gives its chips.

use rune::{PillStyle, Pixels};

use super::*;

pub(super) type LinkPill = Rc<dyn Fn(&str) -> Option<(PillStyle, Option<Pixels>)>>;

impl Markdown {
    /// Draws some links, by destination, as pills ([`El::pill`]): `f` returns `None` for a link's
    /// usual look, or the pill's style and the image before its label, such as a thumbnail. The
    /// label never splits across lines while it fits one. The pill replaces the link's colour and
    /// underline and [`Self::link_style`]; its presses, help and copied text stay the link's.
    ///
    /// ```
    /// # use rune::{Color, PillStyle};
    /// # use rune_kit::{Kit, Markdown};
    /// # let kit = Kit::neutral(true);
    /// let _view = Markdown::new("Compare [Picture 1](picture:p1) with this.")
    ///     .link_pill(|url| url.starts_with("picture:").then(|| (PillStyle::new().bg(Color::WHITE), None)))
    ///     .build(&kit);
    /// ```
    pub fn link_pill(mut self, f: impl Fn(&str) -> Option<(PillStyle, Option<Pixels>)> + 'static) -> Self {
        self.link_pill = Some(Rc::new(f));
        self
    }
}

impl Renderer {
    pub(super) fn pill_of(&self, url: &str) -> Option<(PillStyle, Option<Pixels>)> {
        self.link_pill.as_ref().and_then(|f| f(url))
    }

    /// `e`, the text of `inl`, with the links that are pills drawn as pills.
    pub(super) fn link_pills(&self, e: El, inl: &Inline) -> El {
        inl.links.iter().fold(e, |e, (a, b, url)| match self.pill_of(url) {
            Some((style, Some(image))) => e.pill_with_image(*a..*b, style, image),
            Some((style, None)) => e.pill(*a..*b, style),
            None => e,
        })
    }
}
