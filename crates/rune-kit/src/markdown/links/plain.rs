//! Links the app draws as the text around them ([`Markdown::link_plain`]).

use std::borrow::Cow;

use super::super::*;

pub(in crate::markdown) type LinkPlain = Rc<dyn Fn(&str) -> bool>;

impl Markdown {
    /// Draws the links whose destination `f` names as the text around them, for a link to a thing
    /// that is gone, say: its words keep their emphasis and take the ink around them, with no
    /// underline or icon (inline code in them has no chip, as in any link), and it is no link to the pointer, the keyboard, a screen reader or a
    /// menu. None of the other link settings see it, and inline code
    /// that [`Self::code_link`] would link to such a destination stays code.
    ///
    /// ```
    /// # use rune_kit::{Kit, Markdown};
    /// # let kit = Kit::neutral(true);
    /// let _view = Markdown::new("Ask [Heron](agent:heron) about it.")
    ///     .link_plain(|url| url == "agent:heron")
    ///     .build(&kit);
    /// ```
    pub fn link_plain(mut self, f: impl Fn(&str) -> bool + 'static) -> Self {
        self.link_plain = Some(Rc::new(f));
        self
    }
}

impl Renderer {
    pub(in crate::markdown) fn is_plain(&self, url: &str) -> bool {
        self.link_plain.as_ref().is_some_and(|f| f(url))
    }

    /// `inl` with the links a reader meets: those of [`Renderer::with_code_links`] less the ones
    /// the app draws as plain text.
    pub(in crate::markdown) fn shown_links<'a>(&self, inl: &'a Inline) -> Cow<'a, Inline> {
        let mut inl = self.with_code_links(inl);
        if inl.links.iter().any(|l| self.is_plain(&l.2)) {
            inl.to_mut().links.retain(|l| !self.is_plain(&l.2));
        }
        inl
    }

    /// Feeds what the app says of a link to `url` ([`Markdown::link_mark`],
    /// [`Markdown::link_plain`]) into a memo digest.
    pub(in crate::markdown) fn hash_link_kind(&self, url: &str, h: &mut impl Hasher) {
        self.is_plain(url).hash(h);
        if let Some(mark) = self.mark_of(url) {
            std::fmt::write(&mut memo::HashFmt(h), format_args!("{mark:?}")).ok();
        }
    }
}
