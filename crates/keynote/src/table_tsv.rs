//! Tables as tab-separated text, the way `kn table` prints them.

use crate::{Cell, CellValue, Table};

impl Table {
    /// The cells of `row` (0-based), left to right; `None` past the last row.
    #[must_use]
    pub fn row(&self, row: usize) -> Option<&[Cell]> {
        if row >= self.rows {
            return None;
        }
        let start = row.checked_mul(self.columns)?;
        self.cells.get(start..start.checked_add(self.columns)?)
    }

    /// One line per row, cells separated by tabs, each line ending in `\n` (see
    /// [`CellValue::to_tsv_field`]).
    #[must_use]
    pub fn to_tsv(&self) -> String {
        let mut out = String::new();
        for row in 0..self.rows {
            let cells: Vec<String> = (0..self.columns)
                .map(|c| {
                    self.cell(row, c)
                        .map_or(String::new(), |cell| cell.value.to_tsv_field())
                })
                .collect();
            out.push_str(&cells.join("\t"));
            out.push('\n');
        }
        out
    }
}

impl CellValue {
    /// The value as one tab-separated field: empty and covered cells empty, `?` for a cell
    /// this reader cannot decode yet, numbers as Rust prints them, booleans `TRUE`/`FALSE`,
    /// dates UTC ISO 8601 (`2024-05-01T09:30:00Z`), durations in seconds (`90s`). Tabs and
    /// line breaks in text become spaces so a row stays one line.
    #[must_use]
    pub fn to_tsv_field(&self) -> String {
        match self {
            Self::Empty | Self::Covered => String::new(),
            Self::Unread => "?".into(),
            Self::Text(text) => text.replace(['\t', '\n', '\u{2028}'], " "),
            Self::Number(n) => n.to_string(),
            Self::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
            Self::Date(seconds) => {
                let (y, mo, d, h, mi, s) = crate::calendar(*seconds);
                format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
            }
            Self::Duration(seconds) => format!("{seconds}s"),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Cell, CellValue, Table};

    fn cell(value: CellValue) -> Cell {
        Cell::spanning(value, 1, 1)
    }

    #[test]
    fn fields_and_rows() {
        let table = Table {
            rows: 2,
            columns: 2,
            cells: vec![
                cell(CellValue::Text("a\tb\nc".into())),
                cell(CellValue::Number(2.5)),
                cell(CellValue::Date(0.0)),
                cell(CellValue::Duration(90.0)),
            ],
            frame: None,
            style: crate::TableStyle::default(),
            name: None,
            name_shown: None,
        };
        assert_eq!(table.to_tsv(), "a b c\t2.5\n2001-01-01T00:00:00Z\t90s\n");
        assert_eq!(table.row(1).map(<[Cell]>::len), Some(2));
        assert_eq!(table.row(2), None);
        assert_eq!(CellValue::Unread.to_tsv_field(), "?");
        assert_eq!(CellValue::Bool(false).to_tsv_field(), "FALSE");
    }
}
