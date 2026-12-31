//! Where a table's cell edges fall: stored sizes scaled to the frame, or kept as stored for
//! tables drawn at their natural size (Keynote 6+).

use keynote::{Frame, Table};

/// The frame the table is drawn in: its own, sized by the stored column widths and row
/// heights when the table keeps its natural size.
pub(crate) fn drawn_frame(table: &Table) -> Option<Frame> {
    let style = &table.style;
    let frame = table.frame?;
    let complete = style.column_widths.len() == table.columns && style.row_heights.len() == table.rows;
    if !style.natural_size || !complete || table.rows == 0 || table.columns == 0 {
        return Some(frame);
    }
    Some(Frame {
        width: style.column_widths.iter().sum(),
        height: style.row_heights.iter().sum(),
        ..frame
    })
}

/// Column and row edges in points from the table's top left, scaled to its frame.
pub(crate) struct Edges {
    pub(crate) columns: Vec<f64>,
    pub(crate) rows: Vec<f64>,
}

impl Edges {
    /// Stored sizes, else equal shares of `frame`; `None` without either.
    pub(crate) fn of(table: &Table, frame: Option<&Frame>) -> Option<Self> {
        let edges = |sizes: &[f64], count: usize, total: Option<f64>| -> Option<Vec<f64>> {
            let sizes = if sizes.len() == count && count > 0 {
                sizes.to_vec()
            } else {
                #[allow(clippy::cast_precision_loss)] // a cell count
                let share = total? / count.max(1) as f64;
                vec![share; count]
            };
            let sum: f64 = sizes.iter().sum();
            let scale = total.filter(|_| sum > 0.0).map_or(1.0, |t| t / sum);
            let mut at = 0.0;
            let mut out = vec![0.0];
            for size in sizes {
                at += size * scale;
                out.push(at);
            }
            Some(out)
        };
        Some(Self {
            columns: edges(&table.style.column_widths, table.columns, frame.map(|f| f.width))?,
            rows: edges(&table.style.row_heights, table.rows, frame.map(|f| f.height))?,
        })
    }
}
