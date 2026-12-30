//! Keynote 4-5 table grid lines (facts: `docs/format/apxl-tables.md`, "Table styles"):
//! the table style's vector styles by area, then the grid's explicit gridline runs
//! (`style-run sf:gridline-index` with `vector-style-ref sf:start-index` / `sf:stop-index`,
//! stop exclusive).

use crate::apxl_drawables::Context;
use crate::apxl_styles::lookup;
use crate::apxl_table_style::{chain, sub_chain};
use crate::table_strokes::{AreaStrokes, TableStrokes};
use crate::xml_tree::Element;
use crate::{Stroke, Table};

/// `sf:stroke` (`sf:width`, `sf:color`, `sf:cap`, `sf:pattern sf:type` solid, empty or
/// pattern with `sf:element sf:val` dash lengths in line widths).
fn stroke(context: &Context<'_, '_>, value: &Element) -> Option<Stroke> {
    let value = context.styles.resolve(value);
    let pattern = value.child("pattern");
    let kind = pattern.and_then(|p| p.attribute("type")).unwrap_or("solid");
    let width: f64 = value
        .attribute("width")
        .and_then(|w| w.parse().ok())
        .unwrap_or(1.0);
    if kind == "empty" || width <= 0.0 {
        return None;
    }
    let dashes = if kind == "pattern" {
        let list = pattern.and_then(|p| p.child("pattern"));
        list.iter()
            .flat_map(|l| l.elements())
            .filter_map(|e| e.attribute("val")?.parse::<f64>().ok())
            .map(|d| d * width)
            .collect()
    } else {
        Vec::new()
    };
    Some(Stroke {
        color: crate::apxl_style_props::color(value.child("color")?)?,
        width,
        dashes,
        round: value.attribute("cap") == Some("round"),
        start: None,
        end: None,
    })
}

/// The stroke of vector style property `name` of the table style.
fn vector(context: &Context<'_, '_>, table_style: &[&Element], name: &str) -> Option<Stroke> {
    let style = sub_chain(context, table_style, name);
    lookup(&style, "SFTStrokeProperty", |v| stroke(context, v))
}

/// Sets the grid lines of `table`.
pub(crate) fn lines(
    context: &Context<'_, '_>,
    table_style: &[&Element],
    grid: Option<&Element>,
    table: &mut Table,
) {
    let v = |name: &str| vector(context, table_style, name);
    let area = |inner: &str, border: &str, separator: &str| AreaStrokes {
        inner_horizontal: v(inner),
        inner_vertical: v(inner),
        border_horizontal: v(border),
        border_vertical: v(border),
        separator: v(separator),
    };
    let header = area(
        "SFTDefaultHeaderBodyVectorStyleProperty",
        "SFTDefaultHeaderBorderVectorStyleProperty",
        "SFTDefaultHeaderSeparatorVectorStyleProperty",
    );
    let strokes = TableStrokes {
        body: area(
            "SFTDefaultBodyVectorStyleProperty",
            "SFTDefaultBorderVectorStyleProperty",
            "",
        ),
        header_row: header.clone(),
        header_column: header,
        footer: area(
            "SFTDefaultFooterBodyVectorStyleProperty",
            "SFTDefaultFooterBorderVectorStyleProperty",
            "SFTDefaultFooterSeparatorVectorStyleProperty",
        ),
    };
    let mut lines = strokes.lines(&table.style, table.rows, table.columns);
    for (list, vertical) in [
        ("vertical-gridline-styles", true),
        ("horizontal-gridline-styles", false),
    ] {
        let runs = grid
            .and_then(|g| g.child(list))
            .into_iter()
            .flat_map(Element::elements);
        for run in runs.filter(|r| r.name == "style-run") {
            let Some(line) = run
                .attribute("gridline-index")
                .and_then(|i| i.parse::<usize>().ok())
            else {
                continue;
            };
            for part in run.elements() {
                let index = |name: &str| part.attribute(name).and_then(|i| i.parse::<usize>().ok());
                let (Some(start), Some(stop)) = (index("start-index"), index("stop-index")) else {
                    continue;
                };
                let style = chain(context, part);
                let s = lookup(&style, "SFTStrokeProperty", |v| Some(stroke(context, v))).flatten();
                let stop = stop.min(if vertical { table.rows } else { table.columns });
                for at in start..stop {
                    if vertical {
                        lines.set_vertical(line, at, s.clone());
                    } else {
                        lines.set_horizontal(line, at, s.clone());
                    }
                }
            }
        }
    }
    table.set_lines(lines);
}
