//! Charts in Keynote 2-5 XML (facts: `docs/format/charts.md`): `sf:chart-info` with
//! `sf:chart-type`, a geometry, a chart style and `sf:chart-model` holding the data grid.

use crate::apxl_drawables::Context;
use crate::apxl_geometry::own_frame;
use crate::chart::{Chart, ChartKind};
use crate::chart_grid::grid_series;
use crate::xml_tree::Element;
use crate::Frame;

const MAX_DEPTH: usize = 32;

/// Charts in a drawable (a chart, or a group holding charts), in document order; group
/// children are offset by the group's position as for pictures.
pub(crate) fn collect_charts(context: &Context<'_, '_>, drawable: &Element, out: &mut Vec<Chart>) {
    walk(context, drawable, out, (0.0, 0.0), 0);
}

fn walk(
    context: &Context<'_, '_>,
    element: &Element,
    out: &mut Vec<Chart>,
    offset: (f64, f64),
    depth: usize,
) {
    match element.name.as_str() {
        "chart-info" => out.extend(read(context, element, offset)),
        "group" if depth < MAX_DEPTH => {
            let group = own_frame(element, context.ids).filter(|_| context.relative_groups);
            let origin = group.map_or(offset, |g| (offset.0 + g.x, offset.1 + g.y));
            for child in element.elements() {
                walk(context, child, out, origin, depth + 1);
            }
        }
        _ if depth < MAX_DEPTH => {
            for child in element.elements() {
                walk(context, child, out, offset, depth + 1);
            }
        }
        _ => {}
    }
}

/// `sf:chart-type` codes: (kind, stacked, 3D). Keynote 2-4 also mark 3D with a
/// `chart-perspectivemultiplier` on the 2D code.
fn kind(code: u32) -> (ChartKind, bool, bool) {
    match code {
        1 => (ChartKind::Pie, false, false),
        2 => (ChartKind::Column, false, false),
        3 => (ChartKind::Column, true, false),
        4 => (ChartKind::Bar, false, false),
        5 => (ChartKind::Bar, true, false),
        6 => (ChartKind::Pie, false, true),
        7 => (ChartKind::Column, false, true),
        8 => (ChartKind::Column, true, true),
        9 => (ChartKind::Bar, false, true),
        10 => (ChartKind::Bar, true, true),
        11 => (ChartKind::Area, false, false),
        12 => (ChartKind::Area, true, false),
        13 => (ChartKind::Line, false, false),
        14 => (ChartKind::Line, false, true),
        15 => (ChartKind::Area, false, true),
        16 => (ChartKind::Area, true, true),
        21 => (ChartKind::Scatter, false, false),
        23 | 24 => (ChartKind::Mixed, false, false),
        other => (ChartKind::Other(other), false, false),
    }
}

fn shifted(frame: Frame, offset: (f64, f64)) -> Frame {
    Frame {
        x: frame.x + offset.0,
        y: frame.y + offset.1,
        ..frame
    }
}

fn read(context: &Context<'_, '_>, info: &Element, offset: (f64, f64)) -> Option<Chart> {
    let code = info.attribute("chart-type")?.parse().ok()?;
    let (kind, stacked, three_d) = kind(code);
    let model = info.child("chart-model")?;
    let names = |name: &str| -> Vec<String> {
        model.child(name).map_or_else(Vec::new, |list| {
            list.elements()
                .map(|s| s.attribute("string").unwrap_or_default().to_owned())
                .collect()
        })
    };
    let (rows, columns) = (names("chart-row_names"), names("chart-column_names"));
    if rows.len().saturating_mul(columns.len())
        > usize::try_from(context.limits.max_table_cells).unwrap_or(usize::MAX)
    {
        return None;
    }
    // `chart-data` holds one array per column, one value per row.
    let by_column: Vec<Vec<Option<f64>>> = model
        .child("chart-data")
        .map(|data| {
            data.elements()
                .take(columns.len())
                .map(|column| {
                    column
                        .elements()
                        .take(rows.len())
                        .map(|v| v.attribute("number").and_then(|n| n.parse().ok()))
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    let grid: Vec<Vec<Option<f64>>> = (0..rows.len())
        .map(|r| {
            (0..columns.len())
                .map(|c| by_column.get(c).and_then(|col| col.get(r)).copied().flatten())
                .collect()
        })
        .collect();
    let by_row = model.attribute("chart-direction") != Some("1");
    let (categories, series) = grid_series(kind, rows, columns, &grid, by_row);
    let mut chart = Chart {
        stacked,
        three_d: three_d || info.attribute("chart-perspectivemultiplier").is_some(),
        frame: own_frame(info, context.ids).map(|f| shifted(f, offset)),
        legend: info
            .child("chart-legendInfo")
            .and_then(|l| own_frame(l, context.ids))
            .map(|f| shifted(f, offset)),
        categories,
        series,
        ..Chart::new(kind)
    };
    chart.value_axis.two_axes = code == 24;
    crate::apxl_chart_style::apply(context, info, model, &mut chart);
    crate::apxl_chart_3d::apply(context, info, &mut chart);
    Some(chart)
}
