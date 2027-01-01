//! Charts in Keynote 6+ (facts: `docs/format/charts.md`): a chart drawable (5021) holds
//! its geometry in field 1 and the chart itself in extension field 10000.

use iwork_core::protobuf::{Message, WireValue};
use iwork_core::ObjectStore;

use crate::chart::{Chart, ChartKind};
use crate::chart_grid::grid_series;
use crate::iwa_geometry;
use crate::iwa_media::DataMap;

/// `TSCH.ChartDrawableArchive`.
pub(crate) const CHART_TYPE: u32 = 5021;
const CHART_FIELD: u32 = 10_000;
const NON_STYLE_TYPE: u32 = 5023;
/// Cap on stored rows and columns: a chart grid never sizes an allocation unchecked.
const MAX_GRID: usize = 10_000;

/// Chart field 1: 1 column, 2 bar, 3 line, 4 area, 5 pie, 6-8 stacked column, bar and
/// area, 9 scatter, 10 mixed (Keynote's thumbnails of downloaded decks); `true` = stacked.
fn kind(code: u64) -> (ChartKind, bool) {
    match code {
        1 | 6 => (ChartKind::Column, code == 6),
        2 | 7 => (ChartKind::Bar, code == 7),
        3 => (ChartKind::Line, false),
        4 | 8 => (ChartKind::Area, code == 8),
        5 => (ChartKind::Pie, false),
        9 => (ChartKind::Scatter, false),
        10 => (ChartKind::Mixed, false),
        other => (ChartKind::Other(u32::try_from(other).unwrap_or(u32::MAX)), false),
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
    let (kind, stacked) = kind(body.varint(1).unwrap_or(0));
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
    let (categories, mut series) = grid_series(kind, rows, columns, &values, by_row);
    if kind == ChartKind::Mixed {
        // No per-series kind is stored in the decks seen: the first series is a line, the
        // others columns (inferred from one chart with Keynote's default data).
        for (i, s) in series.iter_mut().enumerate() {
            s.kind = Some(if i == 0 {
                ChartKind::Line
            } else {
                ChartKind::Column
            });
        }
    }
    let non_style = non_style(store, &body);
    // The legend's origin is stored relative to the chart's centre; shown when the
    // non-style's field 20 is 1.
    let shown = non_style.as_ref().and_then(|n| n.varint(20)) == Some(1);
    let legend = frame.filter(|_| shown).and_then(|f| {
        let legend = iwa_geometry::frame(&body.message(3)?)?;
        Some(iwa_geometry::shifted(
            legend,
            (f.x + f.width / 2.0, f.y + f.height / 2.0),
        ))
    });
    let mut chart = Chart {
        frame,
        legend,
        title: non_style.as_ref().and_then(title),
        categories,
        series,
        stacked,
        frame_is_plot: true,
        ..Chart::new(kind)
    };
    crate::iwa_chart_style::paint_series(store, &body, data, &mut chart);
    let texts = crate::iwa_chart_chain::Texts::of(store, &body);
    crate::iwa_chart_axes::read_axes(store, &body, &texts, &mut chart);
    crate::iwa_chart_axes::read_value_labels(store, &body, &texts, &mut chart);
    chart
}

/// Chart field 10 -> non-style (5023), its extension 10000.
fn non_style<'a>(store: &'a ObjectStore, body: &Message<'_>) -> Option<Message<'a>> {
    let id = body.message(10)?.varint(1)?;
    store
        .get(id)
        .filter(|o| o.type_id() == Some(NON_STYLE_TYPE))?
        .message(0)?
        .message(CHART_FIELD)
}

/// Non-style field 23 = title, shown when 21 = 1.
fn title(bag: &Message<'_>) -> Option<String> {
    (bag.varint(21) == Some(1))
        .then(|| bag.string(23).map(str::to_owned))
        .flatten()
}
