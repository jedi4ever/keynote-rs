//! Keynote 4-5 table styling (facts: `docs/format/apxl-tables.md`, "Table styles"): header
//! and footer counts and sizes from the `tabular-model`, cell fills (own `sf:s` cell style,
//! else the table style's area cell style, else banded rows) and grid lines (table style
//! vector styles, then the grid's explicit gridline runs).

use crate::apxl_cell_layout::{cell_layout, merged as merged_layout};
use crate::apxl_drawables::Context;
use crate::apxl_style_props::{alignment, char_style};
use crate::apxl_styles::{lookup, number};
use crate::table_style::Region;
use crate::xml_tree::Element;
use crate::{Alignment, CharStyle, Fill, Table};

/// The table style property holding each area's cell style.
const AREAS: [(Region, &str); 4] = [
    (Region::Body, "SFTDefaultBodyCellStyleProperty"),
    (Region::HeaderRow, "SFTDefaultHeaderRowCellStyleProperty"),
    (Region::HeaderColumn, "SFTDefaultHeaderColumnCellStyleProperty"),
    (Region::Footer, "SFTDefaultFooterRowCellStyleProperty"),
];

/// The style chain (nearest first) of a style element or `*-ref`.
pub(crate) fn chain<'a>(context: &Context<'a, '_>, style: &'a Element) -> Vec<&'a Element> {
    let style = context.styles.resolve(style);
    let chain = context.styles.chain(style.attribute("ID"), None);
    if chain.is_empty() {
        vec![style]
    } else {
        chain
    }
}

/// The style element held by property `name` along `chain`, as its own chain.
pub(crate) fn sub_chain<'a>(
    context: &Context<'a, '_>,
    chain: &[&'a Element],
    name: &str,
) -> Vec<&'a Element> {
    lookup(chain, name, Some)
        .map(|s| self::chain(context, s))
        .unwrap_or_default()
}

/// A fill property; a cell's `textured-fill` names its picture in
/// `filtered-image/unfiltered/data` (shapes use `image-ref`).
fn fill(context: &Context<'_, '_>, chain: &[&Element], name: &str) -> Option<Fill> {
    lookup(chain, name, |value| {
        let mut fill = crate::apxl_shape_style::fill(context, value)?;
        if let Fill::Image {
            entry: entry @ None, ..
        } = &mut fill
        {
            *entry = crate::apxl_media::data_path(context.styles.resolve(value), context.ids);
        }
        Some(fill)
    })
}

/// Styles `table` read from `info` (`tabular-info`); `own` lists (row, column, style id).
pub(crate) fn apply(
    context: &Context<'_, '_>,
    info: &Element,
    own: &[(usize, usize, &str)],
    table: &mut Table,
) {
    let Some(model) = info.child("tabular-model") else {
        return;
    };
    let count = |name: &str| {
        model
            .attribute(name)
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0)
    };
    table.style.header_rows = count("num-header-rows").min(table.rows);
    table.style.header_columns = count("num-header-columns").min(table.columns);
    table.style.footer_rows = count("num-footer-rows").min(table.rows - table.style.header_rows);
    let grid = model.child("grid");
    let sizes = |list: &str, item: &str, attribute: &str, expected: usize| -> Vec<f64> {
        let sizes: Option<Vec<f64>> = grid
            .and_then(|g| g.child(list))
            .map(|l| l.elements().filter(|e| e.name == item))
            .into_iter()
            .flatten()
            .map(|e| e.attribute(attribute)?.parse().ok())
            .collect();
        sizes.filter(|s| s.len() == expected).unwrap_or_default()
    };
    table.style.column_widths = sizes("columns", "grid-column", "width", table.columns);
    table.style.row_heights = sizes("rows", "grid-row", "height", table.rows);
    let table_style = model
        .child("tabular-style-ref")
        .or_else(|| info.child("style").and_then(|s| s.elements().next()))
        .map(|s| chain(context, s))
        .unwrap_or_default();
    let area = |name: &str| fill(context, &sub_chain(context, &table_style, name), "fill");
    let areas = AREAS.map(|(region, name)| (region, area(name)));
    let texts = AREAS.map(|(region, name)| (region, text(context, name, &table_style)));
    let layouts = AREAS.map(|(region, name)| {
        (
            region,
            cell_layout(context, &sub_chain(context, &table_style, name)),
        )
    });
    let banded = lookup(&table_style, "SFTTableBandedRowsProperty", number).is_some_and(|n| n != 0.0);
    let band = banded
        .then(|| fill(context, &table_style, "SFTTableBandedCellFillProperty"))
        .flatten();
    let (rows, columns, header_rows) = (table.rows, table.columns, table.style.header_rows);
    for row in 0..rows {
        for column in 0..columns {
            let region = table.style.region(row, column, rows);
            let mut cell_fill = areas.iter().find(|a| a.0 == region).and_then(|a| a.1.clone());
            if region == Region::Body && (row - header_rows) % 2 == 1 && band.is_some() {
                cell_fill.clone_from(&band);
            }
            let cell = &mut table.cells[row * columns + column];
            cell.fill = cell_fill;
            if let Some((_, (style, alignment))) = texts.iter().find(|t| t.0 == region) {
                cell.text_style.clone_from(style);
                cell.alignment = *alignment;
            }
            if let Some((_, layout)) = layouts.iter().find(|l| l.0 == region) {
                (cell.vertical, cell.padding) = *layout;
            }
        }
    }
    for &(row, column, id) in own {
        let Some(style) = context.styles.chain(Some(id), None).first().copied() else {
            continue;
        };
        let style_chain = chain(context, style);
        let cell = &mut table.cells[row * columns + column];
        if lookup(&style_chain, "fill", |_| Some(())).is_some() || has_unset_fill(&style_chain) {
            cell.fill = fill(context, &style_chain, "fill");
        }
        cell.format = crate::apxl_cell_format::format(context, &style_chain);
        let (own_text, own_alignment) = cell_text(context, &style_chain);
        cell.text_style = merged(own_text, &cell.text_style);
        cell.alignment = own_alignment.or(cell.alignment);
        let own_layout = cell_layout(context, &style_chain);
        (cell.vertical, cell.padding) = merged_layout(own_layout, (cell.vertical, cell.padding));
    }
    crate::apxl_table_lines::lines(context, &table_style, grid, table);
}

/// The text properties of a cell style chain: its `SFTCellStylePropertyParagraphStyle`,
/// then its layout style's `layoutParagraphStyle`.
fn cell_text(context: &Context<'_, '_>, cell: &[&Element]) -> (CharStyle, Option<Alignment>) {
    let mut paragraph = sub_chain(context, cell, "SFTCellStylePropertyParagraphStyle");
    let layout = sub_chain(context, cell, "SFTCellStylePropertyLayoutStyle");
    paragraph.extend(sub_chain(context, &layout, "layoutParagraphStyle"));
    (char_style(&paragraph), alignment(&paragraph))
}

/// The text of the area cell style held by table style property `name`.
fn text(context: &Context<'_, '_>, name: &str, table_style: &[&Element]) -> (CharStyle, Option<Alignment>) {
    cell_text(context, &sub_chain(context, table_style, name))
}

/// `own` with unset properties taken from `area`.
fn merged(own: CharStyle, area: &CharStyle) -> CharStyle {
    CharStyle {
        font: own.font.or_else(|| area.font.clone()),
        size: own.size.or(area.size),
        bold: own.bold.or(area.bold),
        italic: own.italic.or(area.italic),
        color: own.color.or(area.color),
        effects: own.effects.or(&area.effects),
    }
}

/// Whether the nearest `fill` property along `chain` is stored empty (no fill).
fn has_unset_fill(chain: &[&Element]) -> bool {
    chain
        .iter()
        .find_map(|s| s.child("property-map")?.child("fill"))
        .is_some_and(|f| f.elements().next().is_none())
}
