//! Tables: a grid of cells, some merged.

use std::collections::BTreeMap;

use crate::{Anchor, Emu, Error, Fill, Line, TextBody};

/// A table: column widths, row heights, cells and merged ranges.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// Left edge.
    pub x: Emu,
    /// Top edge.
    pub y: Emu,
    columns: Vec<Emu>,
    rows: Vec<Emu>,
    cells: BTreeMap<(usize, usize), Cell>,
    merges: Vec<[usize; 4]>,
}

/// One cell: its text, paint, borders and vertical alignment.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cell {
    /// The text (its insets are the cell's margins).
    pub text: TextBody,
    /// The paint.
    pub fill: Fill,
    /// The line on each side.
    pub borders: Borders,
    /// Where the text sits vertically.
    pub anchor: Anchor,
}

/// The line on each side of a cell; `None` draws none.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Borders {
    /// Left.
    pub left: Option<Line>,
    /// Right.
    pub right: Option<Line>,
    /// Top.
    pub top: Option<Line>,
    /// Bottom.
    pub bottom: Option<Line>,
}

/// How a cell takes part in merged ranges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    /// An ordinary cell, or the top left of a merge spanning rows x columns.
    Origin(usize, usize),
    /// Covered by a merge from the left (`true`) or from above.
    Covered { from_left: bool, from_above: bool },
}

impl Table {
    /// A table at (x, y) with these column widths and row heights, every cell empty.
    #[must_use]
    pub fn new(x: Emu, y: Emu, columns: Vec<Emu>, rows: Vec<Emu>) -> Table {
        Table {
            x,
            y,
            columns,
            rows,
            cells: BTreeMap::new(),
            merges: Vec::new(),
        }
    }

    /// The column widths.
    #[must_use]
    pub fn columns(&self) -> &[Emu] {
        &self.columns
    }

    /// The row heights.
    #[must_use]
    pub fn rows(&self) -> &[Emu] {
        &self.rows
    }

    /// The cell at `row`, `column` (from 0), when inside the grid.
    #[must_use]
    pub fn cell(&self, row: usize, column: usize) -> Option<&Cell> {
        self.cells.get(&(row, column))
    }

    /// The cell at `row`, `column` to change, when inside the grid.
    pub fn cell_mut(&mut self, row: usize, column: usize) -> Option<&mut Cell> {
        if row >= self.rows.len() || column >= self.columns.len() {
            return None;
        }
        Some(self.cells.entry((row, column)).or_default())
    }

    /// Merges `rows` x `columns` cells whose top left is `row`, `column`; that cell's text
    /// and paint show over the whole range.
    ///
    /// # Errors
    /// [`Error::Merge`] when the range is empty, leaves the table or overlaps a merge.
    pub fn merge(&mut self, row: usize, column: usize, rows: usize, columns: usize) -> Result<(), Error> {
        let refuse = |reason| {
            Err(Error::Merge {
                row,
                column,
                rows,
                columns,
                reason,
            })
        };
        if rows == 0 || columns == 0 {
            return refuse("the range is empty");
        }
        let (bottom, right) = (row.saturating_add(rows), column.saturating_add(columns));
        if bottom > self.rows.len() || right > self.columns.len() {
            return refuse("the range leaves the table");
        }
        let overlaps =
            |&[r, c, rs, cs]: &[usize; 4]| r < bottom && row < r + rs && c < right && column < c + cs;
        if self.merges.iter().any(overlaps) {
            return refuse("the range overlaps another merged range");
        }
        self.merges.push([row, column, rows, columns]);
        Ok(())
    }

    /// How the cell at `row`, `column` takes part in merges.
    pub(crate) fn place(&self, row: usize, column: usize) -> Place {
        for &[r, c, rs, cs] in &self.merges {
            if (r, c) == (row, column) {
                return Place::Origin(rs, cs);
            }
            if (r..r + rs).contains(&row) && (c..c + cs).contains(&column) {
                return Place::Covered {
                    from_left: column > c,
                    from_above: row > r,
                };
            }
        }
        Place::Origin(1, 1)
    }
}
