//! How a table looks: header and footer areas, column widths, row heights and grid lines.
//! Cell fills live on [`crate::Cell`]. Facts: `docs/format/keynote-iwa.md` and
//! `docs/format/apxl-tables.md`, "Table styles".

use crate::Stroke;

/// Table-wide styling read from the file; the default (nothing read) means "unknown".
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TableStyle {
    /// Header rows at the top.
    pub header_rows: usize,
    /// Header columns at the left.
    pub header_columns: usize,
    /// Footer rows at the bottom.
    pub footer_rows: usize,
    /// Column widths in points, one per column when stored (else empty).
    pub column_widths: Vec<f64>,
    /// Row heights in points, one per row when stored (else empty).
    pub row_heights: Vec<f64>,
    /// The grid lines, when the table's strokes were read.
    pub lines: Option<GridLines>,
    /// Whether the table is drawn at its stored column widths and row heights from its
    /// frame's top left, not stretched to the frame (Keynote 6+: the drawable's size can be
    /// stale, see `docs/format/keynote-iwa.md`).
    pub natural_size: bool,
}

/// The segments of a table's grid lines, each one cell long; `None` draws no line.
#[derive(Debug, Clone, PartialEq)]
pub struct GridLines {
    rows: usize,
    columns: usize,
    horizontal: Vec<Option<Stroke>>,
    vertical: Vec<Option<Stroke>>,
}

impl GridLines {
    /// No lines on a `rows` x `columns` grid.
    #[must_use]
    pub fn new(rows: usize, columns: usize) -> Self {
        Self {
            rows,
            columns,
            horizontal: vec![None; (rows + 1) * columns],
            vertical: vec![None; (columns + 1) * rows],
        }
    }

    /// The segment of horizontal line `line` (0 = top edge, `rows` = bottom edge) above
    /// column `column`.
    #[must_use]
    pub fn horizontal(&self, line: usize, column: usize) -> Option<&Stroke> {
        (column < self.columns && line <= self.rows)
            .then(|| self.horizontal[line * self.columns + column].as_ref())
            .flatten()
    }

    /// The segment of vertical line `line` (0 = left edge, `columns` = right edge) beside
    /// row `row`.
    #[must_use]
    pub fn vertical(&self, line: usize, row: usize) -> Option<&Stroke> {
        (row < self.rows && line <= self.columns)
            .then(|| self.vertical[line * self.rows + row].as_ref())
            .flatten()
    }

    /// Sets a horizontal segment; out-of-grid positions are ignored.
    pub fn set_horizontal(&mut self, line: usize, column: usize, stroke: Option<Stroke>) {
        if column < self.columns && line <= self.rows {
            self.horizontal[line * self.columns + column] = stroke;
        }
    }

    /// Sets a vertical segment; out-of-grid positions are ignored.
    pub fn set_vertical(&mut self, line: usize, row: usize, stroke: Option<Stroke>) {
        if row < self.rows && line <= self.columns {
            self.vertical[line * self.rows + row] = stroke;
        }
    }

    /// Removes the segments inside a merged cell.
    pub(crate) fn clear_inside(&mut self, row: usize, column: usize, row_span: usize, column_span: usize) {
        for line in row + 1..row + row_span {
            for c in column..column + column_span {
                self.set_horizontal(line, c, None);
            }
        }
        for line in column + 1..column + column_span {
            for r in row..row + row_span {
                self.set_vertical(line, r, None);
            }
        }
    }
}

/// The area of a table a cell belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Region {
    HeaderRow,
    HeaderColumn,
    Footer,
    Body,
}

impl TableStyle {
    /// The area of cell `row`, `column` in a table of `rows` rows: header rows first (so
    /// the corner is a header-row cell), then footer rows, then header columns.
    pub(crate) fn region(&self, row: usize, column: usize, rows: usize) -> Region {
        if row < self.header_rows {
            Region::HeaderRow
        } else if row + self.footer_rows >= rows && self.footer_rows > 0 {
            Region::Footer
        } else if column < self.header_columns {
            Region::HeaderColumn
        } else {
            Region::Body
        }
    }
}

/// Forgets cell picture fills whose picture is not in the package (theme textures of
/// Keynote 4-5 name files of the application, e.g. `theme-files/tile_paper_blue.jpg`).
pub(crate) fn drop_missing_pictures(slides: &mut [crate::Slide], contains: &dyn Fn(&str) -> bool) {
    let cells = slides
        .iter_mut()
        .flat_map(|s| s.tables.iter_mut())
        .flat_map(|t| t.cells.iter_mut());
    for cell in cells {
        if let Some(crate::Fill::Image { entry, .. }) = &mut cell.fill {
            if entry.as_deref().is_some_and(|e| !contains(e)) {
                *entry = None;
            }
        }
    }
}
