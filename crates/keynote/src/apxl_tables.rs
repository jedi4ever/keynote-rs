//! Tables of Keynote 4-5 (`sf:tabular-info`) and 2-3 (`sf:table-info`) XML.
//! Facts: `docs/format/apxl-tables.md`.

use crate::apxl_cell_value::{cell_value, formula_text, rich_storage, span};
use crate::apxl_drawables::Context;
use crate::apxl_styled_text::styled_paragraphs;
use crate::table::TableGrid;
use crate::xml_tree::Element;
use crate::{apxl_obsolete_table, Cell, CellValue, Formula, KeynoteError, Table};

/// Compact (Keynote 5) positions are `row * 256 + column`.
const ROW_STRIDE: u64 = 256;

/// The table of a `tabular-info` or `table-info` element; `Ok(None)` when it does not
/// validate (missing grid, a cell outside the grid).
pub(crate) fn read_table(
    element: &Element,
    context: &Context<'_, '_>,
) -> Result<Option<Table>, KeynoteError> {
    let limits = context.limits;
    if element.name == "table-info" {
        return apxl_obsolete_table::read_table(element, context.styles, limits);
    }
    let Some(grid) = element
        .child("tabular-model")
        .and_then(|model| model.child("grid"))
    else {
        return Ok(None);
    };
    let size = |name: &str| grid.attribute(name).and_then(|v| v.parse::<usize>().ok());
    let (Some(rows), Some(columns)) = (size("numrows"), size("numcols")) else {
        return Ok(None);
    };
    let Some(mut table) = TableGrid::new(rows, columns, &CellValue::Empty, limits)? else {
        return Ok(None);
    };
    let Some(datasource) = grid.child("datasource") else {
        let mut table = table.finish();
        crate::apxl_table_style::apply(context, element, &[], &mut table);
        return Ok(Some(table));
    };
    let mut previous: Option<u64> = None;
    let mut styled = Vec::new();
    for element in datasource.elements() {
        let Some((row, column)) = position(element, &mut previous) else {
            return Ok(None);
        };
        let (row_span, column_span) = (span(element, "row-span"), span(element, "col-span"));
        let mut cell = Cell::spanning(cell_value(element), row_span, column_span);
        cell.formula = formula_text(element).map(Formula::Text);
        if matches!(cell.value, CellValue::Text(_)) {
            cell.paragraphs = rich_storage(element)
                .map(|s| crate::TextBlock::from_styled(styled_paragraphs(s, Some(context.styles))).styled)
                .unwrap_or_default();
        }
        if table.place(row, column, cell).is_none() {
            return Ok(None);
        }
        // Keynote 5 names a cell's own style in `sf:s`, Keynote 4 in a `cell-style-ref` child.
        let own = element
            .attribute("s")
            .or_else(|| element.child("cell-style-ref").and_then(|r| r.attribute("IDREF")));
        if let Some(style) = own {
            styled.push((row, column, style));
        }
    }
    let mut table = table.finish();
    crate::apxl_table_style::apply(context, element, &styled, &mut table);
    // `sf:name` / `sf:name-is-visible` on the `tabular-model`.
    let model = element.child("tabular-model");
    table.name = model.and_then(|m| m.attribute("name")).map(str::to_owned);
    table.name_shown = model
        .and_then(|m| m.attribute("name-is-visible"))
        .map(|v| v == "true");
    Ok(Some(table))
}

/// Keynote 4 cells carry `col` and `row`. Keynote 5 cells step from the previous cell by
/// `ct` (absent = 1) in positions `row * 256 + column`; the first cell's `ct` is absolute.
fn position(element: &Element, previous: &mut Option<u64>) -> Option<(usize, usize)> {
    let number = |name: &str| element.attribute(name).map(|v| v.parse::<u64>().ok());
    if let (Some(column), Some(row)) = (number("col"), number("row")) {
        return Some((usize::try_from(row?).ok()?, usize::try_from(column?).ok()?));
    }
    let step = number("ct").unwrap_or(Some(1))?;
    let at = match *previous {
        None => number("ct").unwrap_or(Some(0))?,
        Some(p) => p.checked_add(step)?,
    };
    *previous = Some(at);
    Some((
        usize::try_from(at / ROW_STRIDE).ok()?,
        usize::try_from(at % ROW_STRIDE).ok()?,
    ))
}
