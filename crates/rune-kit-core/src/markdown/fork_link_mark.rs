//! The app's own icon before a link ([`Markdown::link_mark`]).

use std::hash::Hash;

use rune::InlineIcon;

use super::memo::{HashFmt, PairHasher};
use super::*;

pub(super) type LinkMark = Rc<dyn Fn(&str) -> Option<InlineIcon>>;

impl Markdown {
    /// An icon before some links, by destination, of any scheme: the state of the thing a link
    /// names, say. `None` leaves the link as it is. It draws whether or not the style has
    /// [`MarkdownStyle::link_icons`], and in place of that icon on a web link. The icon stays on
    /// the line of the link's first word, a press on the link's words is still the link's, and
    /// selection and copy skip it. A link with no words gets none, nor does one drawn as a pill
    /// ([`Self::link_pill`]) or refused by [`Self::link_targets`].
    ///
    /// ```
    /// # use rune::{Color, Icon, InlineIcon};
    /// # use rune_kit_core::{Kit, Markdown};
    /// # const DOT: Icon = Icon { name: "dot", view: 16.0, body: r#"<circle cx="8" cy="8" r="8" fill="currentColor"/>"# };
    /// # let kit = Kit::neutral(true);
    /// let _view = Markdown::new("Ask [Heron](agent:heron) about it.")
    ///     .link_mark(|url| url.starts_with("agent:").then(|| InlineIcon::glyph(&DOT).size(8.0).gap(5.0).color(Color::WHITE)))
    ///     .build(&kit);
    /// ```
    pub fn link_mark(mut self, f: impl Fn(&str) -> Option<InlineIcon> + 'static) -> Self {
        self.fork.link_mark = Some(Rc::new(f));
        self
    }
}

impl Renderer<'_> {
    pub(super) fn mark_of(&self, url: &str) -> Option<InlineIcon> {
        self.fork.link_mark.as_ref().and_then(|f| f(url))
    }

    pub(super) fn hash_link_mark(&self, url: &str, h: &mut PairHasher) {
        if self.fork.link_mark.is_some() {
            std::fmt::write(&mut HashFmt(h), format_args!("{:?}", self.mark_of(url))).ok();
        }
    }

    pub(super) fn hash_link_mark_width(&self, url: &str, h: &mut PairHasher) {
        if self.fork.link_mark.is_some() {
            self.mark_of(url).map(|icon| icon.room().to_bits()).hash(h);
        }
    }

    /// A table cell's `(min, max)` content widths with room for the icons before its links.
    pub(super) fn link_mark_content_widths(
        &self,
        inl: &Inline,
        spans: &[Span],
        pills: &[(usize, usize, rune::PillStyle, Option<rune::Pixels>)],
        font: TextStyle,
        widths: (f32, f32),
    ) -> (f32, f32) {
        if self.fork.link_mark.is_none() {
            return widths;
        }
        inl.links.iter().filter(|(a, b, _)| !links::is_link_pill(pills, *a, *b)).fold(widths, |(min, max), (at, end, url)| {
            let Some(icon) = self.mark_of(url).filter(|_| !inl.text[*at..*end].trim().is_empty()) else {
                return (min, max);
            };
            let end = inl.text[*at..].find(char::is_whitespace).map_or(inl.text.len(), |n| at + n);
            let word: Vec<Span> = spans
                .iter()
                .filter(|s| (s.start as usize) < end && *at < s.end as usize)
                .map(|s| Span { start: s.start.saturating_sub(*at as u32), end: s.end.min(end as u32) - *at as u32, ..*s })
                .collect();
            let word = rune::text::content_widths(&inl.text[*at..end], &word, font).0;
            (min.max(icon.room() + word), max + icon.room())
        })
    }
}
