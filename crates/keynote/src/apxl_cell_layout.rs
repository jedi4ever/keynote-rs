//! Vertical alignment and padding of Keynote 4-5 table cells (facts:
//! `docs/format/apxl-tables.md`, "Table styles"): a cell style's
//! `SFTCellStylePropertyLayoutStyle` holds `verticalAlignment` (a number) and `padding`
//! (`sf:padding` with `sf:top`, `sf:left`, `sf:bottom`, `sf:right` in points).

use crate::apxl_drawables::Context;
use crate::apxl_styles::lookup;
use crate::apxl_table_style::sub_chain;
use crate::xml_tree::Element;
use crate::VerticalAlign;

/// What a cell style chain sets: vertical alignment and padding (left, top, right, bottom).
pub(crate) type CellLayout = (Option<VerticalAlign>, Option<[f64; 4]>);

/// The layout of cell style chain `cell` (nearest first).
pub(crate) fn cell_layout(context: &Context<'_, '_>, cell: &[&Element]) -> CellLayout {
    let layout = sub_chain(context, cell, "SFTCellStylePropertyLayoutStyle");
    // 1 = middle as libetonyek prints it; 0 top and 2 bottom are inferred from the order.
    let whole = |value: &Element| value.attribute("number")?.parse::<i64>().ok();
    let vertical = lookup(&layout, "verticalAlignment", whole).map(|v| match v {
        1 => VerticalAlign::Middle,
        2 => VerticalAlign::Bottom,
        _ => VerticalAlign::Top,
    });
    let padding = lookup(&layout, "padding", |value| {
        let side = |name: &str| value.attribute(name).and_then(|v| v.parse::<f64>().ok());
        Some([side("left")?, side("top")?, side("right")?, side("bottom")?])
    });
    (vertical, padding)
}

/// `own` with unset parts taken from `area`.
pub(crate) fn merged(own: CellLayout, area: CellLayout) -> CellLayout {
    (own.0.or(area.0), own.1.or(area.1))
}
