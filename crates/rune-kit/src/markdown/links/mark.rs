//! The app's own icon before a link ([`Markdown::link_mark`]).

use rune::InlineIcon;

use super::super::*;

pub(in crate::markdown) type LinkMark = Rc<dyn Fn(&str) -> Option<InlineIcon>>;

impl Markdown {
    /// An icon before some links, by destination, of any scheme: the state of the thing a link
    /// names, say. `None` leaves the link as it is. It draws whether or not the style has
    /// [`MarkdownStyle::link_icons`], and in place of that icon on a web link. The icon stays on
    /// the line of the link's first word, a press on the link's words is still the link's, and
    /// selection and copy skip it. A link with no words gets none, nor does one drawn as a pill
    /// ([`Self::link_pill`]) or as plain text ([`Self::link_plain`]).
    ///
    /// ```
    /// # use rune::{Color, Icon, InlineIcon};
    /// # use rune_kit::{Kit, Markdown};
    /// # const DOT: Icon = Icon { name: "dot", view: 16.0, body: r#"<circle cx="8" cy="8" r="8" fill="currentColor"/>"# };
    /// # let kit = Kit::neutral(true);
    /// let _view = Markdown::new("Ask [Heron](agent:heron) about it.")
    ///     .link_mark(|url| url.starts_with("agent:").then(|| InlineIcon::glyph(&DOT).size(8.0).gap(5.0).color(Color::WHITE)))
    ///     .build(&kit);
    /// ```
    pub fn link_mark(mut self, f: impl Fn(&str) -> Option<InlineIcon> + 'static) -> Self {
        self.link_mark = Some(Rc::new(f));
        self
    }
}

impl Renderer {
    pub(in crate::markdown) fn mark_of(&self, url: &str) -> Option<InlineIcon> {
        self.link_mark.as_ref().and_then(|f| f(url))
    }

    /// The app's icons in `inl`, whose links are the [`Renderer::shown_links`], each before the
    /// first word of its link.
    fn marks<'a>(&'a self, inl: &'a Inline) -> impl Iterator<Item = (usize, InlineIcon)> + 'a {
        inl.links.iter().filter(|_| self.link_mark.is_some()).filter_map(|(a, b, url)| {
            let label = inl.text.get(*a..*b)?;
            let at = a + label.find(|c: char| !c.is_whitespace())?;
            Some((at, self.mark_of(url)?))
        })
    }

    /// `e`, the text of `inl`, with the app's icons before its links.
    pub(super) fn link_marks(&self, e: El, inl: &Inline) -> El {
        self.marks(inl).fold(e, |e, (at, icon)| e.inline_icon(at, icon))
    }

    /// A table cell's `(min, max)` content widths with the app's icons in it: each takes its room,
    /// and holds to the word after it.
    pub(in crate::markdown) fn mark_content_widths(&self, inl: &Inline, spans: &[Span], font: TextStyle, (min, max): (f32, f32)) -> (f32, f32) {
        if self.link_mark.is_none() {
            return (min, max);
        }
        let inl = &*self.shown_links(inl);
        self.marks(inl).fold((min, max), |(min, max), (at, icon)| {
            let end = inl.text[at..].find(char::is_whitespace).map_or(inl.text.len(), |n| at + n);
            let word: Vec<Span> = spans
                .iter()
                .filter(|s| (s.start as usize) < end && at < s.end as usize)
                .map(|s| Span { start: s.start.saturating_sub(at as u32), end: s.end.min(end as u32) - at as u32, ..*s })
                .collect();
            let word = rune::text::content_widths(&inl.text[at..end], &word, font).0;
            (min.max(icon.room() + word), max + icon.room())
        })
    }
}
