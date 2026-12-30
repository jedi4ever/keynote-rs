use iwork_core::{IworkError, Limits};

/// What a table cell holds.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    /// No value.
    Empty,
    /// Covered by a merged cell to its left or above.
    Covered,
    /// Stored in a form this reader does not decode yet (Keynote 6+ cells, unknown cells).
    Unread,
    /// Text; paragraphs separated by `\n`.
    Text(String),
    /// A number as stored (percentages as fractions, e.g. 10% is 0.1).
    Number(f64),
    /// A boolean.
    Bool(bool),
    /// A date and time: seconds since 2001-01-01 00:00 UTC (see [`crate::calendar()`]).
    Date(f64),
    /// A duration in seconds.
    Duration(f64),
}

/// One cell: its value and how many rows and columns it spans (1 for an unmerged cell).
/// For formula cells the value is the result the application stored.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// The value.
    pub value: CellValue,
    /// Rows spanned, at least 1.
    pub row_span: u32,
    /// Columns spanned, at least 1.
    pub column_span: u32,
}

/// A table: `rows` x `columns` cells in row-major order.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// Number of rows.
    pub rows: usize,
    /// Number of columns.
    pub columns: usize,
    /// The cells, row by row.
    pub cells: Vec<Cell>,
    /// Where the table sits on the slide, when known.
    pub frame: Option<crate::Frame>,
}

impl Table {
    /// The cell at `row`, `column` (0-based).
    #[must_use]
    pub fn cell(&self, row: usize, column: usize) -> Option<&Cell> {
        if column >= self.columns {
            return None;
        }
        self.cells
            .get(row.checked_mul(self.columns)?.checked_add(column)?)
    }
}

/// Builds a table, validating every placement.
pub(crate) struct TableGrid {
    table: Table,
}

impl TableGrid {
    /// An all-`fill` grid; `Ok(None)` for an empty grid.
    ///
    /// # Errors
    /// [`IworkError::LimitExceeded`] above `limits.max_table_cells`.
    pub(crate) fn new(
        rows: usize,
        columns: usize,
        fill: &CellValue,
        limits: &Limits,
    ) -> Result<Option<Self>, IworkError> {
        let count = (rows as u64).saturating_mul(columns as u64);
        IworkError::check("cells in one table", count, limits.max_table_cells)?;
        if count == 0 {
            return Ok(None);
        }
        let blank = Cell {
            value: fill.clone(),
            row_span: 1,
            column_span: 1,
        };
        let cells = vec![blank; rows * columns];
        Ok(Some(Self {
            table: Table {
                rows,
                columns,
                cells,
                frame: None,
            },
        }))
    }

    /// Puts `cell` at `row`, `column`; `None` when that is outside the grid or the cell's
    /// span would leave it.
    pub(crate) fn place(&mut self, row: usize, column: usize, cell: Cell) -> Option<()> {
        let fits = |start: usize, span: u32, size: usize| {
            span >= 1 && start.checked_add(span as usize).is_some_and(|end| end <= size)
        };
        if !fits(row, cell.row_span, self.table.rows) || !fits(column, cell.column_span, self.table.columns) {
            return None;
        }
        let index = row * self.table.columns + column;
        self.table.cells[index] = cell;
        Some(())
    }

    /// Sets every cell of `row` to `value`; `None` when the row is outside the grid.
    pub(crate) fn fill_row(&mut self, row: usize, value: &CellValue) -> Option<()> {
        let columns = self.table.columns;
        let cells = self
            .table
            .cells
            .get_mut(row.checked_mul(columns)?..(row + 1) * columns)?;
        for cell in cells {
            cell.value = value.clone();
        }
        Some(())
    }

    /// The table, with every cell under a merged cell's span marked covered.
    pub(crate) fn finish(mut self) -> Table {
        let columns = self.table.columns;
        for index in 0..self.table.cells.len() {
            let (row_span, column_span) = (
                self.table.cells[index].row_span,
                self.table.cells[index].column_span,
            );
            let (row, column) = (index / columns, index % columns);
            for r in row..row + row_span as usize {
                for c in column..column + column_span as usize {
                    if (r, c) != (row, column) {
                        self.table.cells[r * columns + c].value = CellValue::Covered;
                    }
                }
            }
        }
        self.table
    }
}
