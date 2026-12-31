//! Table-wide stroke roles (one per kind of grid line in each area) and how they become
//! grid-line segments. Facts: `docs/format/keynote-iwa.md` and `docs/format/apxl-tables.md`,
//! "Table styles". A role that is `None` draws no line.

use crate::table_style::{GridLines, Region, TableStyle};
use crate::Stroke;

/// Strokes by role. `inner_*` are lines between two cells of the same area, `border` the
/// table's outer edge along that area, `separator` the line between that area and the body.
#[derive(Debug, Clone, Default)]
pub(crate) struct AreaStrokes {
    pub inner_horizontal: Option<Stroke>,
    pub inner_vertical: Option<Stroke>,
    pub border_horizontal: Option<Stroke>,
    pub border_vertical: Option<Stroke>,
    pub separator: Option<Stroke>,
}

/// The four areas' strokes.
#[derive(Debug, Clone, Default)]
pub(crate) struct TableStrokes {
    pub body: AreaStrokes,
    pub header_row: AreaStrokes,
    pub header_column: AreaStrokes,
    pub footer: AreaStrokes,
}

impl TableStrokes {
    fn area(&self, region: Region) -> &AreaStrokes {
        match region {
            Region::Body => &self.body,
            Region::HeaderRow => &self.header_row,
            Region::HeaderColumn => &self.header_column,
            Region::Footer => &self.footer,
        }
    }

    /// The line between two cells of different areas: the header row's separator when one
    /// side is a header row, else the footer's, else the header column's.
    fn between(&self, a: Region, b: Region) -> Option<&Stroke> {
        let pick = [Region::HeaderRow, Region::Footer, Region::HeaderColumn]
            .into_iter()
            .find(|r| *r == a || *r == b)?;
        self.area(pick).separator.as_ref()
    }

    /// Grid lines of a `rows` x `columns` table with the areas of `style`.
    pub(crate) fn lines(&self, style: &TableStyle, rows: usize, columns: usize) -> GridLines {
        let mut lines = GridLines::new(rows, columns);
        let region = |r: usize, c: usize| style.region(r, c, rows);
        for line in 0..=rows {
            for column in 0..columns {
                let above = line.checked_sub(1).map(|r| region(r, column));
                let below = (line < rows).then(|| region(line, column));
                let stroke = match (above, below) {
                    (Some(a), Some(b)) if a == b => self.area(a).inner_horizontal.as_ref(),
                    (Some(a), Some(b)) => self.between(a, b),
                    (Some(edge), None) | (None, Some(edge)) => self.area(edge).border_horizontal.as_ref(),
                    (None, None) => None,
                };
                lines.set_horizontal(line, column, stroke.cloned());
            }
        }
        for line in 0..=columns {
            for row in 0..rows {
                let left = line.checked_sub(1).map(|c| region(row, c));
                let right = (line < columns).then(|| region(row, line));
                let stroke = match (left, right) {
                    (Some(a), Some(b)) if a == b => self.area(a).inner_vertical.as_ref(),
                    (Some(a), Some(b)) => self.between(a, b),
                    (Some(edge), None) | (None, Some(edge)) => self.area(edge).border_vertical.as_ref(),
                    (None, None) => None,
                };
                lines.set_vertical(line, row, stroke.cloned());
            }
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::{AreaStrokes, TableStrokes};
    use crate::table_style::TableStyle;
    use crate::{Color, Stroke};

    #[allow(clippy::unnecessary_wraps)] // every role is an Option
    fn line(width: f64) -> Option<Stroke> {
        let color = Color {
            red: 0.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
            ..Color::default()
        };
        Some(Stroke {
            color,
            width,
            dashes: Vec::new(),
            round: false,
            start: None,
            end: None,
        })
    }

    #[test]
    fn each_segment_takes_its_areas_role() {
        // 3 x 3, one header row and one header column.
        let style = TableStyle {
            header_rows: 1,
            header_columns: 1,
            ..TableStyle::default()
        };
        let strokes = TableStrokes {
            body: AreaStrokes {
                inner_horizontal: line(1.0),
                inner_vertical: line(2.0),
                border_horizontal: line(3.0),
                border_vertical: line(4.0),
                separator: None,
            },
            header_row: AreaStrokes {
                border_horizontal: line(5.0),
                border_vertical: line(6.0),
                separator: line(7.0),
                ..AreaStrokes::default()
            },
            header_column: AreaStrokes {
                inner_horizontal: line(8.0),
                separator: line(9.0),
                border_vertical: line(10.0),
                border_horizontal: line(11.0),
                ..AreaStrokes::default()
            },
            footer: AreaStrokes::default(),
        };
        let lines = strokes.lines(&style, 3, 3);
        let w = |s: Option<&Stroke>| s.map(|s| s.width);
        assert_eq!(w(lines.horizontal(0, 1)), Some(5.0), "top edge of the header row");
        assert_eq!(w(lines.vertical(1, 0)), None, "inside the header row: no role");
        assert_eq!(
            w(lines.horizontal(1, 0)),
            Some(7.0),
            "header row over header column"
        );
        assert_eq!(w(lines.horizontal(1, 2)), Some(7.0), "header row over body");
        assert_eq!(w(lines.vertical(1, 1)), Some(9.0), "header column beside body");
        assert_eq!(w(lines.horizontal(2, 0)), Some(8.0), "inside the header column");
        assert_eq!(w(lines.horizontal(2, 2)), Some(1.0));
        assert_eq!(w(lines.vertical(2, 2)), Some(2.0));
        assert_eq!(w(lines.horizontal(3, 2)), Some(3.0), "bottom edge of the body");
        assert_eq!(
            w(lines.horizontal(3, 0)),
            Some(11.0),
            "bottom edge of the header column"
        );
        assert_eq!(w(lines.vertical(3, 1)), Some(4.0), "right edge of the body");
        assert_eq!(
            w(lines.vertical(0, 2)),
            Some(10.0),
            "left edge of the header column"
        );
        assert_eq!(w(lines.vertical(0, 0)), Some(6.0), "left edge of the header row");
    }
}
