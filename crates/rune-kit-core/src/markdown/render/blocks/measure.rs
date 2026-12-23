//! Where each block sits across the column: upstream's [`MarkdownStyle::prose_width`], and the
//! fork's [`MarkdownStyle::prose_measure`], which holds prose to a centred measure and lets
//! everything else take the column.

use rune::{Direction, El, el, row};

use super::is_prose_block;
use crate::markdown::render::{Flow, Renderer};
use crate::markdown::{Block, MarkdownStyle, QuoteKind, bidi};

/// The key of a list or quote inside the row that starts it where the measure starts. The row
/// has the block's own key.
pub(in crate::markdown) const SPAN_KEY: &str = "measure";

/// Where a block sits across its column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::markdown) enum Place {
    /// All of it.
    Column,
    /// As wide as it is, in the middle.
    Centred,
    /// At most `width` wide, with `room` of that left empty past its lines.
    Capped { width: f32, centred: bool, room: f32 },
    /// From the start of a centred measure to the column's end.
    Spanning(f32),
}

impl Place {
    /// What a memo's digest hashes it by.
    pub(in crate::markdown) fn bits(self) -> (u8, u32, u32) {
        match self {
            Place::Column => (0, 0, 0),
            Place::Centred => (1, 0, 0),
            Place::Capped { width, centred, room } => (2 + u8::from(centred), width.to_bits(), room.to_bits()),
            Place::Spanning(measure) => (4, measure.to_bits(), 0),
        }
    }

    /// `drawn`, which reads in `dir`, at this place.
    pub(super) fn put(self, drawn: El, dir: Option<Direction>) -> El {
        match self {
            Place::Column => drawn,
            Place::Centred => drawn.self_center(),
            Place::Capped { width, centred, room } => {
                let drawn = match room {
                    0.0 => drawn,
                    room if dir == Some(Direction::Rtl) => drawn.pl(room),
                    room => drawn.pr(room),
                };
                let drawn = drawn.max_w(width);
                if centred { drawn.self_center() } else { drawn }
            }
            Place::Spanning(measure) => {
                let drawn = drawn.key(SPAN_KEY).grow(1.0).flex_basis(measure).min_w(0.0);
                bidi::directed(row().w_full().child(el().grow(1.0)).child(drawn), dir)
            }
        }
    }
}

/// Whether `b` holds blocks that keep the measure beside blocks that run past it.
fn holds(b: &Block) -> bool {
    matches!(b, Block::List { .. } | Block::Quote(_))
}

/// Whether `b` keeps the measure at the top level. A `<details>` block takes the column.
fn measured(b: &Block) -> bool {
    is_prose_block(b) && !matches!(b, Block::Quote(q) if matches!(q.kind, QuoteKind::Details { .. }))
}

/// Whether `b`, inside a block that [`holds`] it, runs past the measure to the column's end.
fn wide(b: &Block) -> bool {
    matches!(b, Block::Image { .. } | Block::Table(_) | Block::Mermaid(_))
}

impl MarkdownStyle {
    /// The widest a top-level block of prose runs, whichever setting caps it.
    pub(super) fn prose_cap(&self) -> Option<f32> {
        self.fork.lines.filter(|_| self.fork.measure.is_some()).or(self.fork.measure).or(self.prose_width)
    }
}

impl Renderer<'_> {
    /// Where `b` sits. A top-level one also sets the flow its own blocks are drawn in.
    pub(super) fn enter_block(&self, b: &Block, top_level: bool) -> Place {
        let Some(measure) = self.s.fork.measure else {
            // With centred prose, every top-level block but a table is capped and centred; a
            // table sizes and centres itself (see [`MarkdownStyle::prose_center`]).
            let caps = top_level && (is_prose_block(b) || (self.s.prose_center && !matches!(b, Block::Table(_))));
            return self.capped(self.s.prose_width.filter(|_| caps));
        };
        let line = matches!(b, Block::Para(_) | Block::Heading(..));
        if !top_level {
            let flow = self.flow.get();
            let past = self.s.fork.lines.filter(|_| line).map_or(0.0, |lines| (measure - lines).max(0.0));
            return match flow.measure_end.filter(|_| !holds(b) && !wide(b)) {
                Some(end) => Place::Capped { width: (end - past - flow.inset).max(0.0), centred: false, room: 0.0 },
                None => Place::Column,
            };
        }
        let (place, before) = match b {
            b if measured(b) && holds(b) => {
                let before = self.s.text_width.map_or(0.0, |width| (width - measure).max(0.0) / 2.0);
                (Place::Spanning(measure), before)
            }
            // The block's own padding is what is left past its lines, so its text keeps the
            // block's key, which a selection finds it by.
            b if measured(b) => {
                let room = match (self.s.fork.lines, self.s.text_width) {
                    (Some(lines), Some(width)) => (measure.min(width) - lines).max(0.0),
                    _ => 0.0,
                };
                (Place::Capped { width: measure, centred: true, room }, 0.0)
            }
            Block::Image { .. } => (Place::Centred, 0.0),
            _ => (Place::Column, 0.0),
        };
        let measure_end = measured(b).then_some(before + measure);
        self.flow.set(Flow { inset: before, measure_end, ..self.flow.get() });
        place
    }

    /// Where a trailing child on a line of its own sits, under `last`.
    pub(super) fn trailing_place(&self, last: Option<&Block>) -> Place {
        match self.s.fork.measure {
            Some(measure) => Place::Capped { width: measure, centred: true, room: 0.0 },
            None => {
                let caps = last.is_some_and(|b| is_prose_block(b) || (self.s.prose_center && !matches!(b, Block::Table(_))));
                self.capped(self.s.prose_width.filter(|_| caps))
            }
        }
    }

    fn capped(&self, width: Option<f32>) -> Place {
        width.map_or(Place::Column, |width| Place::Capped { width, centred: self.s.prose_center, room: 0.0 })
    }

    /// `width`, the text width a leaf `b` may take, held to the measure around it.
    pub(super) fn measured_width(&self, b: &Block, width: Option<f32>) -> Option<f32> {
        match self.flow.get().measure_end.filter(|_| !wide(b)) {
            Some(end) => Some(width.map_or(end, |w| w.min(end))),
            None => width,
        }
    }
}
