//! Highlights an app can press ([`Markdown::on_highlight`]) or strike through
//! ([`Highlight::strike`]).

use rune::el::{LinkFn, LinkHoverFn, LinkSecondaryFn};

use super::*;

/// The link id a pressable highlight's words carry, ahead of its key: no destination starts with NUL.
const PRESS: &str = "\0highlight:";

/// Connects a text's link presses to [`Markdown::on_highlight`]'s handler.
#[derive(Clone)]
pub(in crate::markdown) struct HighlightWire(Rc<dyn Fn(El) -> El>);

impl Highlight {
    /// Draws a line through the highlighted words, in their colour, as a deletion shows.
    pub fn strike(mut self) -> Self {
        self.custom_mut().strike = true;
        self
    }
}

impl Markdown {
    /// Called with a highlight's key ([`Highlight::key`], or [`Markdown::highlight_key`]) when it
    /// is clicked, or pressed with Enter or Space while focused: each of
    /// [`Markdown::highlights`] is then a button named by its words, in prose, tables, code and
    /// diffs. A link inside one still opens as a link.
    pub fn on_highlight<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        let f = Rc::new(f);
        self.fork.on_highlight = Some(HighlightWire(Rc::new(move |e: El| {
            let f = f.clone();
            e.on_link(move |s: &mut S, key: &str, tx: &mut Tx| f(s, key, tx))
        })));
        self
    }
}

impl Renderer<'_> {
    /// Whether highlights are buttons, whose handler a memoised text would keep from an earlier
    /// view.
    pub(in crate::markdown) fn presses_highlights(&self) -> bool {
        self.fork.on_highlight.is_some() && !self.highlights.is_empty()
    }

    /// `e`, a text holding its highlights and links, with the highlights that strike struck and
    /// those a press reaches made buttons.
    pub(in crate::markdown) fn act_on_highlights(&self, e: El) -> El {
        if self.highlights.is_empty() {
            return e;
        }
        let Some(t) = e.text.as_deref() else { return e };
        let keyed: Vec<(Range<usize>, String)> =
            t.cold.highlights.iter().filter_map(|h| Some((h.range(), h.key.as_ref()?.to_string()))).collect();
        let strikes: Vec<Range<usize>> = keyed.iter().filter(|(_, key)| self.strikes(key)).map(|(r, _)| r.clone()).collect();
        let e = strikes.into_iter().fold(e, |e, r| e.strike(r.start, r.end, None));
        match &self.fork.on_highlight {
            Some(wire) => press(e, wire, &keyed),
            None => e,
        }
    }

    fn strikes(&self, key: &str) -> bool {
        self.highlights.iter().enumerate().any(|(i, (_, h))| {
            h.custom().is_some_and(|c| c.strike && c.key.as_deref().map_or_else(|| Markdown::highlight_key(i) == key, |k| k == key))
        })
    }
}

/// `e` with each of `keyed`, less the links inside it, a button `wire` hears.
fn press(mut e: El, wire: &HighlightWire, keyed: &[(Range<usize>, String)]) -> El {
    let Some(t) = &mut e.text else { return e };
    let links: Vec<Range<usize>> = t.cold.links.iter().map(|l| l.start as usize..l.end as usize).collect();
    let buttons: Vec<Link> = keyed
        .iter()
        .flat_map(|(range, key)| {
            let id = format!("{PRESS}{key}");
            outside(range.clone(), &links).into_iter().map(move |piece| Link::new(piece, id.clone()).role("button").hover(LinkPaint::new()))
        })
        .collect();
    if buttons.is_empty() {
        return e;
    }
    // A text has one handler for every link in it: a highlight's id goes to the highlights', and
    // the links' own handlers never see one.
    let (link, secondary, hover) = (t.cold.on_link.take(), t.cold.on_link_secondary.take(), t.cold.on_link_hover.take());
    let mut e = (wire.0)(buttons.into_iter().fold(e, El::link));
    let Some(t) = &mut e.text else { return e };
    let highlight = t.cold.on_link.take();
    t.cold.on_link = Some(LinkFn(Rc::new(move |s, id, tx| match (id.strip_prefix(PRESS), &highlight, &link) {
        (Some(key), Some(f), _) => (f.0)(s, key, tx),
        (None, _, Some(f)) => (f.0)(s, id, tx),
        _ => {}
    })));
    if let Some(f) = secondary {
        t.cold.on_link_secondary = Some(LinkSecondaryFn(Rc::new(move |s, id, p, tx| {
            if !id.starts_with(PRESS) {
                (f.0)(s, id, p, tx);
            }
        })));
    }
    if let Some(f) = hover {
        t.cold.on_link_hover = Some(LinkHoverFn(Rc::new(move |s, id, rect, tx| {
            if id.is_some_and(|id| id.starts_with(PRESS)) {
                (f.0)(s, None, None, tx);
            } else {
                (f.0)(s, id, rect, tx);
            }
        })));
    }
    e
}

/// `range` less the parts `links` cover, in order.
fn outside(range: Range<usize>, links: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut out = vec![range];
    for l in links {
        out = out.into_iter().flat_map(|r| [r.start..r.end.min(l.start), r.start.max(l.end)..r.end]).filter(|r| r.start < r.end).collect();
    }
    out
}
