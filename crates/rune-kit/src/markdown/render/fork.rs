//! The fork's hooks into block rendering: italic quotes, finished tasks and the prose measure.

use super::super::*;
use super::{Flow, Renderer};

/// Whether `b` keeps [`MarkdownStyle::prose_measure`] at the top level: the blocks a reader
/// reads line by line, not the tables, code, diagrams and pictures that want the room.
fn measured(b: &Block) -> bool {
    matches!(b, Block::Para(_) | Block::Heading(..) | Block::List { .. } | Block::Quote(_) | Block::Alert(..))
}

/// Whether `b` sits centered in a column that keeps a [`MarkdownStyle::prose_measure`]: the
/// measured prose, and a picture narrower than the column.
fn centered(b: &Block) -> bool {
    measured(b) || matches!(b, Block::Image { .. })
}

/// Whether `b` holds blocks that keep the measure beside blocks that take the column: measured
/// at the top level, it then starts where the measure starts and runs to the column's end, its
/// lines held to the measure and its pictures and tables running past it.
fn holds(b: &Block) -> bool {
    matches!(b, Block::List { .. } | Block::Quote(_) | Block::Alert(..) | Block::Details { .. })
}

/// Whether `b`, inside a block that [`holds`] others, runs past the measure to the column's end.
fn wide(b: &Block) -> bool {
    matches!(b, Block::Image { .. } | Block::Table(_) | Block::Mermaid(_))
}

/// How a block sits against [`MarkdownStyle::prose_measure`], and the flow around it.
#[derive(Clone, Copy)]
pub(in crate::markdown) struct Place {
    /// A top-level measured block's measure, and whether it holds others.
    own: Option<(f32, bool)>,
    /// The measure a block inside a held one keeps.
    held: Option<f32>,
    center: bool,
    outer: Flow,
}

/// The hyphens inside each `code` range of `text`, each with the character after it, for
/// [`El::no_wrap_ranges`]: a line ends before or after a name such as `cargo-mutants`, not inside
/// it. An app that draws inline code itself keeps its names whole as [`Markdown`] does.
pub fn code_hyphens(text: &str, code: impl IntoIterator<Item = Range<usize>>) -> Vec<Range<usize>> {
    let code = code.into_iter().filter_map(|r| Some((r.start, text.get(r)?)));
    code.flat_map(|(start, code)| {
        code.match_indices('-').filter_map(move |(at, _)| {
            let next = code[at + 1..].chars().next().filter(|c| !c.is_whitespace())?;
            Some(start + at..start + at + 1 + next.len_utf8())
        })
    })
    .collect()
}

impl Renderer {
    pub(in crate::markdown) fn flow_font(&self, style: TextStyle) -> TextStyle {
        TextStyle { italic: style.italic || self.flow.get().italic, ..style }
    }

    pub(in crate::markdown) fn flow_strike(&self, e: El, len: usize) -> El {
        if self.flow.get().struck { e.strike(0, len, None) } else { e }
    }

    /// The blocks of a list item about to be drawn `inset` in: a checked task's in the style's
    /// done colour and struck through, when the style sets one; any other item's not struck.
    pub(in crate::markdown) fn enter_item(&self, task: Option<(TaskState, usize)>, inset: f32) {
        let flow = self.flow.get();
        let flow = Flow { measure: flow.measure.map(|m| (m - inset).max(0.0)), ..flow };
        self.flow.set(match self.s.task.done.filter(|_| matches!(task, Some((TaskState::Done, _)))) {
            Some(done) => Flow { ink: Some(done), struck: true, ..flow },
            None => Flow { struck: false, ..flow },
        });
    }

    /// Where `b` sits against the prose measure; a top-level measured block draws narrower than
    /// the column by what the measure leaves over, and one that holds others by what it leaves
    /// before the measure, until [`Self::leave`].
    pub(in crate::markdown) fn enter_measure(&self, b: &Block, top_level: bool) -> Place {
        let outer = self.flow.get();
        let own = self.s.prose_measure.filter(|_| top_level && measured(b)).map(|m| (m, holds(b)));
        if let Some((measure, spans)) = own {
            let before = self.s.text_width.map_or(0.0, |width| (width - measure).max(0.0) / if spans { 2.0 } else { 1.0 });
            self.flow.set(Flow { inset: outer.inset + before, measure: spans.then_some(measure), ..outer });
        }
        let past_lines = match (self.s.prose_measure, self.s.prose_lines) {
            (Some(measure), Some(lines)) if matches!(b, Block::Para(_) | Block::Heading(..)) => (measure - lines).max(0.0),
            _ => 0.0,
        };
        let held = outer.measure.filter(|_| own.is_none() && !holds(b) && !wide(b)).map(|m| (m - past_lines).max(0.0));
        let center = top_level && self.s.prose_measure.is_some() && centered(b) && !own.is_some_and(|(_, spans)| spans);
        Place { own, held, center, outer }
    }

    /// What [`MarkdownStyle::prose_lines`] leaves between a line's end and the measure's, in a
    /// column as wide as [`MarkdownStyle::text_width`]. The block's own padding holds it, so the
    /// text keeps the block's key and place, which selections find it by.
    fn room_past_lines(&self, measure: f32) -> f32 {
        let (Some(lines), Some(width)) = (self.s.prose_lines, self.s.text_width) else { return 0.0 };
        (measure.min(width) - lines).max(0.0)
    }

    pub(in crate::markdown) fn leave(&self, place: Place) {
        self.flow.set(place.outer);
    }

    /// `drawn`, keyed `key` and `top` below the block before it, at its place against the
    /// prose measure: a block that holds others stands in a row from the measure's start to the
    /// column's end, which takes the key.
    pub(in crate::markdown) fn place(&self, place: Place, drawn: El, dir: Option<rune::Direction>, key: String, top: f32) -> El {
        let drawn = match (place.own, place.held) {
            (Some((measure, true)), _) => drawn.grow_from(1.0, measure),
            (Some((measure, false)), _) => {
                let drawn = drawn.w_full().max_w(measure);
                match self.room_past_lines(measure) {
                    0.0 => drawn,
                    room if dir == Some(rune::Direction::Rtl) => drawn.pl(room),
                    room => drawn.pr(room),
                }
            }
            (None, Some(measure)) => drawn.w_full().max_w(measure),
            (None, None) => drawn,
        };
        let drawn = if place.center { drawn.self_center() } else { drawn };
        match place.own {
            Some((_, true)) => bidi::directed(row().w_full().child(el().grow(1.0)).child(drawn), dir).key(key).mt(top),
            _ => drawn.key(key).mt(top),
        }
    }

    /// The width a diagram here is laid out for: the room a table in its place gets, from its
    /// start to the column's end, capped by [`MarkdownStyle::diagram_max_width`], which is the
    /// whole room when no text width is set.
    pub(in crate::markdown) fn diagram_room(&self, top_level: bool) -> f32 {
        let cap = self.s.diagram.max_width;
        self.s.text_width.map_or(cap, |width| {
            let column = if top_level { width } else { self.s.prose_width.map_or(width, |pw| pw.min(width)) };
            (column - self.flow.get().inset).max(0.0).min(cap)
        })
    }

    /// The text width a leaf block inside a held block may take: the measure left to it.
    pub(in crate::markdown) fn measured_width(&self, width: Option<f32>) -> Option<f32> {
        let flow = self.flow.get();
        match flow.measure {
            Some(m) => Some(width.map_or(flow.inset + m, |w| w.min(flow.inset + m))),
            None => width,
        }
    }
}
