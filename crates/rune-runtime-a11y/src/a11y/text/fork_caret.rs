//! The spaces a terminal program left before its cursor, as in "$ ", are text its row reads, when
//! the app says what the row reads.

/// The column of `g`'s caret when it stands on row `k`, which has a reading line.
pub(super) fn before(g: &crate::el::grid::Grid, k: usize) -> Option<u16> {
    let (col, _) = g.caret.filter(|&(_, row)| usize::from(row) == k)?;
    g.rows[k].reading_line_text().map(|_| col.min(g.cols))
}
