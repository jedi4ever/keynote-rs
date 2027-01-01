//! Tables: the grid at its stored column widths and row heights, merged ranges, and each
//! cell edge taken from the grid line it sits on (so both cells sharing an edge carry it:
//! programs differ in which neighbour's border wins).

use keynote::{CellValue, Table};
use pptx_writer::Item;

use crate::context::Context;
use crate::units::emu;

pub(crate) fn table(t: &Table, cx: &mut Context) -> Option<Item> {
    let frame = t.frame?;
    let (rows, columns) = (t.rows, t.columns);
    if rows == 0 || columns == 0 {
        return None;
    }
    #[allow(clippy::cast_precision_loss)] // table sizes are small
    let even = |total: f64, n: usize| vec![total / n as f64; n];
    let widths = if t.style.column_widths.len() == columns {
        t.style.column_widths.clone()
    } else {
        even(frame.width, columns)
    };
    let heights = if t.style.row_heights.len() == rows {
        t.style.row_heights.clone()
    } else {
        even(frame.height, rows)
    };
    let mut out = pptx_writer::Table::new(
        emu(frame.x),
        emu(frame.y),
        widths.iter().map(|w| emu(w.max(0.0))).collect(),
        heights.iter().map(|h| emu(h.max(0.0))).collect(),
    );
    for r in 0..rows {
        for c in 0..columns {
            let Some(cell) = t.cell(r, c) else { continue };
            if cell.value == CellValue::Covered {
                continue;
            }
            let (row_span, column_span) =
                (span(cell.row_span, rows - r), span(cell.column_span, columns - c));
            if row_span > 1 || column_span > 1 {
                // A span the grid cannot hold was refused by the reader already.
                let _ = out.merge(r, c, row_span, column_span);
            }
            let edges = t.style.lines.as_ref().map(|g| {
                [
                    g.vertical(c, r),
                    g.vertical(c + column_span, r),
                    g.horizontal(r, c),
                    g.horizontal(r + row_span, c),
                ]
            });
            let size = (
                widths[c..c + column_span].iter().sum(),
                heights[r..r + row_span].iter().sum(),
            );
            if let Some(target) = out.cell_mut(r, c) {
                *target = crate::table_cell::cell(cell, edges, size, cx);
            }
        }
    }
    Some(Item::Table(out))
}

fn span(stored: u32, room: usize) -> usize {
    usize::try_from(stored.max(1)).unwrap_or(1).min(room)
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
