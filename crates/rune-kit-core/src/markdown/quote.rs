//! The fork's block quotes: a plain one, a GFM alert and a `<details>` block are one [`Quote`]
//! of different [`QuoteKind`]s, so whatever walks a quote's blocks (search, copying, source maps,
//! memo digests) walks all three.

use std::ops::{Deref, DerefMut};

use super::render::Flow;
use super::*;

mod icons;

/// Blocks inside a block: what a `>` quote, a GFM alert or a `<details>` block holds. It reads
/// as its `Vec` of blocks.
#[derive(Clone, Default, PartialEq)]
pub struct Quote {
    pub kind: QuoteKind,
    /// The blocks inside. A `<details>` block's first is always its summary, a paragraph that is
    /// empty when the source names none.
    pub blocks: Vec<Block>,
}

/// What holds a [`Quote`]'s blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum QuoteKind {
    /// A `>` block quote.
    #[default]
    Plain,
    /// A block quote that opens with `[!NOTE]` or another [`Alert`]'s name.
    Alert(Alert),
    /// A `<details>` block, and whether its tag says `open` (see [`Markdown::details`]).
    Details { open: bool },
}

/// A GFM alert's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl Alert {
    /// The title it draws, as github.com names it.
    pub fn title(self) -> &'static str {
        match self {
            Alert::Note => "Note",
            Alert::Tip => "Tip",
            Alert::Important => "Important",
            Alert::Warning => "Warning",
            Alert::Caution => "Caution",
        }
    }
}

impl From<BlockQuoteKind> for Alert {
    fn from(kind: BlockQuoteKind) -> Self {
        match kind {
            BlockQuoteKind::Note => Alert::Note,
            BlockQuoteKind::Tip => Alert::Tip,
            BlockQuoteKind::Important => Alert::Important,
            BlockQuoteKind::Warning => Alert::Warning,
            BlockQuoteKind::Caution => Alert::Caution,
        }
    }
}

/// A plain quote prints as its blocks, as upstream's `Block::Quote(Vec<Block>)` does.
impl std::fmt::Debug for Quote {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.kind {
            QuoteKind::Plain => self.blocks.fmt(f),
            kind => f.debug_struct("Quote").field("kind", &kind).field("blocks", &self.blocks).finish(),
        }
    }
}

impl From<Vec<Block>> for Quote {
    fn from(blocks: Vec<Block>) -> Self {
        Quote { kind: QuoteKind::Plain, blocks }
    }
}

impl Deref for Quote {
    type Target = Vec<Block>;
    fn deref(&self) -> &Vec<Block> {
        &self.blocks
    }
}

impl DerefMut for Quote {
    fn deref_mut(&mut self) -> &mut Vec<Block> {
        &mut self.blocks
    }
}

/// The source byte a `<details>` block's tag starts at. Its maps are one longer than its blocks:
/// the last maps the tag, so the tag moves with the others whenever the source shifts.
fn tag_at(quote: &Quote, maps: &[BlockMap]) -> Option<usize> {
    match maps.get(quote.len()) {
        Some(BlockMap::Code(tag)) => tag.0.first().map(|e| e.src().start),
        _ => None,
    }
}

/// Whether each `<details>` block is open, and what pressing its summary does.
#[derive(Clone)]
pub(super) struct DetailsWire {
    open: Rc<dyn Fn(usize, bool) -> bool>,
    press: Rc<dyn Fn(El, usize, bool) -> El>,
}

impl Markdown {
    /// Lets people open and close `<details>` blocks, whose open state the app keeps.
    /// `open(at, open_tag)` says whether the block whose `<details>` tag starts at source byte
    /// `at` shows its body (`open_tag`: whether the tag says `open`); a press on its summary
    /// calls `toggle(state, at, open, tx)` with the state it asks for. Without this call, every
    /// `<details>` block shows its body and its summary does nothing.
    pub fn details<S: 'static>(
        mut self,
        open: impl Fn(usize, bool) -> bool + 'static,
        toggle: impl Fn(&mut S, usize, bool, &mut Tx) + 'static,
    ) -> Self {
        let toggle = Rc::new(toggle);
        self.fork.details = Some(DetailsWire {
            open: Rc::new(open),
            press: Rc::new(move |e: El, at: usize, open: bool| {
                let toggle = toggle.clone();
                e.on_press(move |s: &mut S, tx: &mut Tx| toggle(s, at, open, tx))
            }),
        });
        self
    }
}

/// The width of an alert's rule, in its colour.
const ALERT_RULE: f32 = 3.0;
/// The room an alert keeps above its title and below its last block.
const ALERT_PAD: f32 = 8.0;

/// `quote`'s own margins, which only a plain one lets its blocks' pass through.
pub(super) fn margins(quote: &Quote, s: &MarkdownStyle) -> (f32, f32) {
    match quote.kind {
        QuoteKind::Plain | QuoteKind::Alert(_) => (s.block_margin[1][0], s.block_margin[1][1]),
        QuoteKind::Details { .. } => (0.0, 12.0),
    }
}

impl Renderer<'_> {
    /// The flow of `quote`'s blocks inside `outer`. An alert keeps the text's own colour, and a
    /// `<details>` block its place in the column too.
    pub(super) fn quote_flow(&self, quote: &Quote, outer: Flow) -> Flow {
        let q = self.s.quote;
        let (ink, inset) = match quote.kind {
            QuoteKind::Plain => (q.text.or(outer.ink), q.width + q.pad),
            QuoteKind::Alert(_) => (outer.ink, ALERT_RULE + q.pad),
            QuoteKind::Details { .. } => (outer.ink, 0.0),
        };
        Flow { ink, inset: outer.inset + inset, quoted: true, ..outer }
    }

    /// `quote` around `drawn`, the column of its blocks.
    pub(super) fn quote_element(&self, quote: &Quote, maps: &[BlockMap], drawn: El) -> El {
        let q = self.s.quote;
        match quote.kind {
            QuoteKind::Plain => row().role("blockquote").w_full()
                .child(el().w(q.width).h_full().radius((q.width / 2.0).min(1.0)).fill(self.s.quote_rule))
                .child(drawn.shrink().pl(q.pad)),
            QuoteKind::Alert(alert) => self.alert(alert, drawn),
            QuoteKind::Details { open } => self.details(quote, open, tag_at(quote, maps), drawn),
        }
    }

    fn alert(&self, alert: Alert, mut drawn: El) -> El {
        let ink = self.s.fork.alerts[alert as usize];
        let title = row()
            .key("title")
            .gap(8.0)
            .items_center()
            .mb(4.0)
            .child(icon(icons::of(alert), 16.0).key("icon").color(ink).a11y_hidden())
            .child(text(alert.title()).font(TextStyle { size: 15.0, weight: 600.0, ..self.s.body }).color(ink));
        let blocks = std::mem::take(&mut drawn.children);
        row().role("note").label(alert.title()).w_full()
            .child(el().w(ALERT_RULE).h_full().fill(ink))
            .child(col().grow(1.0).shrink().py(ALERT_PAD).pl(self.s.quote.pad).child(title).children(blocks))
    }

    /// A `<details>` block: its summary, which opens and closes it through [`Markdown::details`],
    /// over the rest of its blocks while it is open.
    fn details(&self, quote: &Quote, open: bool, at: Option<usize>, mut drawn: El) -> El {
        let wire = self.fork.details.as_ref().zip(at);
        let shown = wire.is_none_or(|(d, at)| (d.open)(at, open));
        let mut blocks = std::mem::take(&mut drawn.children).into_iter();
        let marker = row()
            .w(16.0)
            .items_center()
            .a11y_hidden()
            .child(icon(if shown { &crate::glyphs::TRIANGLE_DOWN } else { &crate::glyphs::TRIANGLE_RIGHT }, 16.0).key("marker").color(self.s.muted));
        let name = match quote.first() {
            Some(Block::Para(summary)) => unpadded_cow(&summary.text).into_owned(),
            _ => String::new(),
        };
        let mut head = row()
            .key("summary")
            .role("button")
            .label(name)
            .expanded(shown)
            .w_full()
            .child(marker)
            .children(blocks.next().map(|summary| summary.grow(1.0).shrink()));
        if let Some((d, at)) = wire {
            head = (d.press)(head.cursor(Cursor::Pointer), at, !shown);
        }
        let body = shown.then(|| {
            let first = blocks.next().map(|b| b.mt(8.0));
            col().w_full().children(first).children(blocks)
        });
        col().role("group").w_full().child(head).children(body)
    }
}
