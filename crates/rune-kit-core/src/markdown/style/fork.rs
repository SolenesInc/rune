//! The fork's part of [`MarkdownStyle`].

use std::hash::{Hash, Hasher};

use super::*;

/// What the fork adds to [`MarkdownStyle`].
#[derive(Clone, Debug)]
pub(in crate::markdown) struct ForkStyle {
    /// GFM alerts' colours: note, tip, important, warning, caution.
    pub(in crate::markdown) alerts: [Color; 5],
    /// See [`MarkdownStyle::prose_measure`].
    pub(in crate::markdown) measure: Option<f32>,
    /// See [`MarkdownStyle::prose_lines`].
    pub(in crate::markdown) lines: Option<f32>,
}

impl Hash for ForkStyle {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let ForkStyle { alerts, measure, lines } = self;
        (alerts, measure.map(f32::to_bits), lines.map(f32::to_bits)).hash(h);
    }
}

impl ForkStyle {
    pub(super) fn new(dark: bool) -> Self {
        // GitHub's own.
        let alerts = if dark {
            ["#4493f8", "#3fb950", "#ab7df8", "#d29922", "#f85149"]
        } else {
            ["#0969da", "#1a7f37", "#8250df", "#9a6700", "#cf222e"]
        };
        ForkStyle { alerts: alerts.map(|h| rune::color::hex(h).unwrap_or_default()), measure: None, lines: None }
    }
}

impl MarkdownStyle {
    /// GFM alerts' colours, for their rule, icon and title: note, tip, important, warning,
    /// caution (github.com's by default).
    pub fn alerts(mut self, colors: [Color; 5]) -> Self {
        self.fork.alerts = colors;
        self.invalidate_digest();
        self
    }

    /// The widest a top-level paragraph, heading, list or quote runs, centred in the column, as
    /// a web page's `max-width` and `margin-inline: auto` on those blocks keep a reading measure
    /// while everything else takes the whole column (none by default). A picture narrower than
    /// the column sits in its middle. A top-level list or quote starts where the measure starts
    /// and runs to the column's end: its lines and code keep the measure, and its pictures,
    /// tables and diagrams run on to the column's end.
    ///
    /// It takes the place of [`Self::prose_width`], whose [`Self::prose_center`] holds code,
    /// diagrams and pictures to the measure too.
    pub fn prose_measure(mut self, points: f32) -> Self {
        self.prose_width = None;
        self.fork.measure = (points.is_finite() && points > 0.0).then_some(points);
        self.invalidate_digest();
        self
    }

    /// The widest a line runs in a block that keeps [`Self::prose_measure`], from the measure's
    /// start, as a page sets `max-width: 65ch` on text in a column its other blocks fill (the
    /// whole measure by default). Code in a list or a quote keeps the measure. It takes effect
    /// once [`Self::text_width`] is set.
    pub fn prose_lines(mut self, points: f32) -> Self {
        self.fork.lines = (points.is_finite() && points > 0.0).then_some(points);
        self.invalidate_digest();
        self
    }
}
