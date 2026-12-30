//! Charts in Keynote 6+ (facts: `docs/format/charts.md`): a chart drawable (5021) holds
//! its geometry in field 1 and the chart itself in extension field 10000.

use iwork_core::protobuf::{Message, WireValue};
use iwork_core::ObjectStore;

use crate::chart::{grid_series, Chart, ChartKind};
use crate::iwa_geometry;
use crate::iwa_media::DataMap;

/// `TSCH.ChartDrawableArchive`.
pub(crate) const CHART_TYPE: u32 = 5021;
const CHART_FIELD: u32 = 10_000;
const NON_STYLE_TYPE: u32 = 5023;
/// Cap on stored rows and columns: a chart grid never sizes an allocation unchecked.
const MAX_GRID: usize = 10_000;

/// Chart field 1 codes seen in the corpus: 1 column, 5 pie.
fn kind(code: u64) -> ChartKind {
    match code {
        1 => ChartKind::Column,
        5 => ChartKind::Pie,
        other => ChartKind::Other(u32::try_from(other).unwrap_or(u32::MAX)),
    }
}

/// A grid value `{1: number (double)}`; `None` for an empty cell.
fn value(cell: &Message<'_>) -> Option<f64> {
    cell.fields().iter().rev().find_map(|f| match f.value {
        WireValue::Fixed64(bits) if f.number == 1 => Some(f64::from_bits(bits)).filter(|v| v.is_finite()),
        _ => None,
    })
}

/// The chart of drawable `message`; `offset` is the enclosing groups' position.
pub(crate) fn read(store: &ObjectStore, message: &Message<'_>, data: &DataMap, offset: (f64, f64)) -> Chart {
    let frame = iwa_geometry::drawable_frame(message).map(|f| iwa_geometry::shifted(f, offset));
    let Some(body) = message.message(CHART_FIELD) else {
        return Chart {
            frame,
            ..Chart::new(ChartKind::Other(0))
        };
    };
    let kind = kind(body.varint(1).unwrap_or(0));
    let grid = body.message(7);
    let names = |field: u32| -> Vec<String> {
        grid.as_ref()
            .map(|g| {
                g.repeated_strings(field)
                    .take(MAX_GRID)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let (rows, columns) = (names(1), names(2));
    let values: Vec<Vec<Option<f64>>> = grid
        .as_ref()
        .map(|g| {
            g.repeated_messages(3)
                .take(rows.len())
                .map(|row| {
                    row.repeated_messages(1)
                        .take(columns.len())
                        .map(|c| value(&c))
                        .collect()
                })
                .collect()
        })
        .unwrap_or_default();
    // Series direction 1: each row is a series (both corpus charts).
    let by_row = body.varint(5).is_none_or(|d| d == 1);
    let (categories, series) = grid_series(kind, rows, columns, &values, by_row);
    // The legend frame is stored relative to the chart's position.
    let legend = frame.and_then(|f| {
        let legend = iwa_geometry::frame(&body.message(3)?)?;
        Some(iwa_geometry::shifted(legend, (f.x, f.y)))
    });
    let mut chart = Chart {
        frame,
        legend,
        title: title(store, &body),
        categories,
        series,
        ..Chart::new(kind)
    };
    crate::iwa_chart_style::paint_series(store, &body, data, &mut chart);
    chart
}

/// Chart field 10 -> non-style (5023), extension 10000: 23 = title, shown when 21 = 1.
fn title(store: &ObjectStore, body: &Message<'_>) -> Option<String> {
    let id = body.message(10)?.varint(1)?;
    let non_style = store
        .get(id)
        .filter(|o| o.type_id() == Some(NON_STYLE_TYPE))?
        .message(0)?;
    let bag = non_style.message(CHART_FIELD)?;
    (bag.varint(21) == Some(1))
        .then(|| bag.string(23).map(str::to_owned))
        .flatten()
}
