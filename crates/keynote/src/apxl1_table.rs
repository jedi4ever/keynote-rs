//! Keynote 1 tables (facts: `docs/format/apxl1.md`, "Tables"): a `plugin` whose
//! `plugin-data` holds `plugin:table size="{w, h}"`. Grid points are `plugin:node pos="{x, y}"`
//! (y up from the table's bottom); each `plugin:element` is a cell from its `tl` to its `br`
//! node, holding `content`; each `plugin:segment` is one drawn grid-line piece between two
//! nodes. The master's `Sticks` prototype plug-in gives the text, fill and border defaults.

use std::collections::HashMap;

use crate::apxl1_props::{alignment, char_style, color, fill, Chain};
use crate::apxl1_slide::Keynote1;
use crate::table::TableGrid;
use crate::xml_tree::Element;
use crate::{Cell, CellValue, Frame, GridLines, KeynoteError, Size, Stroke, Table};

/// `{x, y}` as numbers.
fn braces(text: &str) -> Option<(f64, f64)> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (x, y) = inner.split_once(',')?;
    let pair = (x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?);
    (pair.0.is_finite() && pair.1.is_finite()).then_some(pair)
}

/// The value after the `string` key `key` in a `prototype-data` list.
fn property<'a>(data: &'a Element, key: &str) -> Option<&'a Element> {
    let mut items = data.elements();
    while let Some(item) = items.next() {
        if item.name == "string" && item.text() == key {
            return items.next();
        }
    }
    None
}

/// The table of a `plugin`; `None` when it holds none or its grid does not validate.
pub(crate) fn table<'a>(k1: &Keynote1<'a, '_>, plugin: &'a Element) -> Result<Option<Table>, KeynoteError> {
    let Some(table) = plugin.child("plugin-data").and_then(|d| d.child("table")) else {
        return Ok(None);
    };
    let mut nodes = HashMap::new();
    let mut found = Vec::new();
    table.find_all("node", &mut found);
    for node in found {
        if let (Some(id), Some(pos)) = (node.attribute("ident"), node.attribute("pos").and_then(braces)) {
            nodes.insert(id, pos);
        }
    }
    let edges = |pick: fn(&(f64, f64)) -> f64, descending: bool| {
        let mut values: Vec<f64> = nodes.values().map(pick).collect();
        values.sort_by(|a, b| {
            if descending {
                b.total_cmp(a)
            } else {
                a.total_cmp(b)
            }
        });
        values.dedup();
        values
    };
    let (xs, ys) = (edges(|p| p.0, false), edges(|p| p.1, true));
    let (Some(columns), Some(rows)) = (xs.len().checked_sub(1), ys.len().checked_sub(1)) else {
        return Ok(None);
    };
    let Some(mut grid) = TableGrid::new(rows, columns, &CellValue::Empty, k1.limits)? else {
        return Ok(None);
    };
    let at = |id: Option<&str>| -> Option<(usize, usize)> {
        let (x, y) = nodes.get(id?)?;
        let index = |list: &[f64], v: f64| list.iter().position(|e| e.total_cmp(&v).is_eq());
        Some((index(&ys, *y)?, index(&xs, *x)?))
    };
    let defaults = k1.table_defaults();
    let lookup = |key: &str| defaults.iter().find_map(|d| property(d, key));
    let text_defaults: Vec<&Element> = lookup("CPTextProperty").into_iter().collect();
    let cell_fill = lookup("CPFillProperty").and_then(fill);
    for element in table.elements().filter(|e| e.name == "element") {
        let (Some((row, column)), Some((end_row, end_column))) =
            (at(element.attribute("tl")), at(element.attribute("br")))
        else {
            return Ok(None);
        };
        let span = |from: usize, to: usize| u32::try_from(to.checked_sub(from).filter(|n| *n > 0)?).ok();
        let (Some(row_span), Some(column_span)) = (span(row, end_row), span(column, end_column)) else {
            return Ok(None);
        };
        let mut chain = element.child("content").into_iter().collect::<Vec<_>>();
        let value = chain.first().map_or(CellValue::Empty, |c| cell_value(c));
        chain.extend(text_defaults.iter().copied());
        let chain = Chain(chain);
        let cell = Cell {
            fill: cell_fill.clone(),
            text_style: char_style(&chain),
            alignment: alignment(&chain),
            ..Cell::spanning(value, row_span, column_span)
        };
        if grid.place(row, column, cell).is_none() {
            return Ok(None);
        }
    }
    let mut table_out = grid.finish();
    table_out.style.column_widths = xs.windows(2).map(|w| w[1] - w[0]).collect();
    table_out.style.row_heights = ys.windows(2).map(|w| w[0] - w[1]).collect();
    if let Some(stroke) = border(k1, &lookup) {
        let mut lines = GridLines::new(rows, columns);
        for segment in table.elements().filter(|e| e.name == "segment") {
            let (Some(start), Some(end)) = (at(segment.attribute("start")), at(segment.attribute("end")))
            else {
                continue;
            };
            if start.0 == end.0 {
                for column in start.1.min(end.1)..start.1.max(end.1) {
                    lines.set_horizontal(start.0, column, Some(stroke.clone()));
                }
            } else if start.1 == end.1 {
                for row in start.0.min(end.0)..start.0.max(end.0) {
                    lines.set_vertical(start.1, row, Some(stroke.clone()));
                }
            }
        }
        table_out.set_lines(lines);
    }
    let size = table.attribute("size").and_then(braces);
    let origin = plugin.attribute("transformation").and_then(translation);
    table_out.frame = size
        .zip(origin)
        .and_then(|((w, h), (x, y))| Frame::checked(x, y, Size::checked(w, h)?));
    Ok(Some(table_out))
}

/// A cell's `content` text (paragraphs joined by `\n`, trimmed); empty text is no value.
fn cell_value(content: &Element) -> CellValue {
    let paragraphs = crate::apxl1_text::content_paragraphs(&Chain(vec![content]));
    let text: Vec<String> = paragraphs.iter().map(crate::Paragraph::text).collect();
    let text = text.join("\n").trim().to_owned();
    if text.is_empty() {
        CellValue::Empty
    } else {
        CellValue::Text(text)
    }
}

/// The border: `CPBorderColorProperty`, `CPStrokeWidthProperty`, drawn when the
/// `CPStrokePatternProperty` dash style (or the one its `reference id-ref` names) is solid.
fn border<'a>(k1: &Keynote1<'a, '_>, lookup: &dyn Fn(&str) -> Option<&'a Element>) -> Option<Stroke> {
    let pattern = lookup("CPStrokePatternProperty")?;
    let pattern = match pattern.name.as_str() {
        "reference" => named_dash_style(k1, pattern.attribute("id-ref")?)?,
        _ => pattern,
    };
    if pattern.attribute("pattern") != Some("solid") {
        return None;
    }
    let mut stroke_color = color(&lookup("CPBorderColorProperty")?.text())?;
    let opacity = lookup("CPBorderOpacityProperty").and_then(|o| o.text().trim().parse::<f64>().ok());
    stroke_color.alpha *= opacity.unwrap_or(1.0).clamp(0.0, 1.0);
    let width = lookup("CPStrokeWidthProperty")?
        .text()
        .trim()
        .parse::<f64>()
        .ok()?;
    (width > 0.0 && width.is_finite()).then_some(Stroke {
        color: stroke_color,
        width,
        dashes: Vec::new(),
        round: false,
        start: None,
        end: None,
    })
}

fn named_dash_style<'a>(k1: &Keynote1<'a, '_>, id: &str) -> Option<&'a Element> {
    [k1.master, k1.theme].into_iter().flatten().find_map(|holder| {
        let mut styles = Vec::new();
        holder.find_all("dash-style", &mut styles);
        styles.into_iter().find(|s| s.attribute("id") == Some(id))
    })
}

fn translation(text: &str) -> Option<(f64, f64)> {
    let parts: Vec<f64> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    match parts.as_slice() {
        [_, _, _, _, x, y] => Some((*x, *y)),
        _ => None,
    }
}
