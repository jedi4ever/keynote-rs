//! Keynote 2-3 tables (`sf:table-info` / `tableInfoTable`): cells bounded by table vectors.

use iwork_core::Limits;

use crate::apxl_styled_text::styled_paragraphs;
use crate::apxl_styles::Styles;
use crate::table::TableGrid;
use crate::xml_tree::Element;
use crate::{Cell, CellValue, KeynoteError, Table};

/// A table vector is a grid line: axis 1 = vertical (x = along), axis 0 = horizontal.
/// Column edges are the distinct x positions, row edges the distinct y positions; a cell
/// spans from the positions of its min side to its max side. Cell text keeps its runs.
pub(crate) fn read_table<'a>(
    element: &'a Element,
    styles: &Styles<'a>,
    limits: &Limits,
) -> Result<Option<Table>, KeynoteError> {
    let mut vectors = Vec::new();
    element.find_all("table-vector", &mut vectors);
    let Some(lines) = vectors.iter().map(|v| line(v)).collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    let edges = |axis: &str| {
        let mut positions: Vec<f64> = lines.iter().filter(|l| l.1 == axis).map(|l| l.2).collect();
        positions.sort_by(f64::total_cmp);
        positions.dedup();
        positions
    };
    let (xs, ys) = (edges("1"), edges("0"));
    let (Some(columns), Some(rows)) = (xs.len().checked_sub(1), ys.len().checked_sub(1)) else {
        return Ok(None);
    };
    let Some(mut table) = TableGrid::new(rows, columns, &CellValue::Empty, limits)? else {
        return Ok(None);
    };
    let mut cells = Vec::new();
    element.find_all("table-cell", &mut cells);
    for cell in cells {
        let side = |name: &str, edges: &[f64]| {
            let id = cell.child(name)?.attribute("IDREF")?;
            let along = lines.iter().find(|l| l.0 == id)?.2;
            edges.iter().position(|e| e.total_cmp(&along).is_eq())
        };
        let bounds = (
            side("tableCellMinXSide-ref", &xs),
            side("tableCellMaxXSide-ref", &xs),
        );
        let rows_of = (
            side("tableCellMinYSide-ref", &ys),
            side("tableCellMaxYSide-ref", &ys),
        );
        let (Some(x0), Some(x1), Some(y0), Some(y1)) = (bounds.0, bounds.1, rows_of.0, rows_of.1) else {
            return Ok(None);
        };
        let (Some(column_span), Some(row_span)) = (span(x0, x1), span(y0, y1)) else {
            return Ok(None);
        };
        let text = || {
            let storage = cell.child("tableCellContent")?.child("text-storage")?;
            let block = crate::TextBlock::from_styled(styled_paragraphs(storage, Some(styles)));
            (!block.paragraphs.is_empty()).then_some(block)
        };
        let (value, paragraphs) = match stored_value(cell) {
            Some(value) => (value, Vec::new()),
            None => text().map_or((CellValue::Empty, Vec::new()), |b| {
                (CellValue::Text(b.paragraphs.join("\n")), b.styled)
            }),
        };
        let mut placed = Cell::spanning(value, row_span, column_span);
        placed.paragraphs = paragraphs;
        if table.place(y0, x0, placed).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(table.finish()))
}

fn span(start: usize, end: usize) -> Option<u32> {
    u32::try_from(end.checked_sub(start).filter(|n| *n > 0)?).ok()
}

/// `tableCellValue/number` (formula results, formatted numbers) as a number; the cell's
/// text then is the formatted display (`10,00 Kč`, `TRUE`), which is a style matter.
fn stored_value(cell: &Element) -> Option<CellValue> {
    let number = cell
        .child("tableCellValue")?
        .child("number")?
        .attribute("number")?;
    number.parse().ok().map(CellValue::Number)
}

/// A vector's `(ID, axis, along)`.
fn line(vector: &Element) -> Option<(&str, &str, f64)> {
    let along = vector.attribute("tableVectorAlong")?.parse::<f64>().ok()?;
    Some((
        vector.attribute("ID")?,
        vector.attribute("tableVectorAxis")?,
        along,
    ))
}
