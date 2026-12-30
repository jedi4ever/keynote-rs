//! Series paint of Keynote 6+ charts (facts: `docs/format/charts.md`): series styles
//! (5028) carry a property bag in extension field 10000 with one fill per chart kind.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::chart::{Chart, ChartKind};
use crate::iwa_media::DataMap;
use crate::{Color, Fill};

const SERIES_STYLE_TYPE: u32 = 5028;
const BAG_FIELD: u32 = 10_000;
const MAX_PARENTS: usize = 32;

/// Bag field of the fill a kind of plot uses: 11 area, 12 bar, 13 column, 17 pie
/// (14 is the template's default fill, 15 / 16 the mixed area and column fills).
fn fill_field(kind: ChartKind) -> u32 {
    match kind {
        ChartKind::Area => 11,
        ChartKind::Bar => 12,
        ChartKind::Pie => 17,
        _ => 13,
    }
}

/// The series style `id`, then its parents (style field 1 -> field 3).
fn style_chain(store: &ObjectStore, id: Option<u64>) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    while let Some(id) = next.filter(|_| out.len() < MAX_PARENTS) {
        let Some(style) = store
            .get(id)
            .filter(|o| o.type_id() == Some(SERIES_STYLE_TYPE))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        next = style
            .message(1)
            .and_then(|b| b.message(3))
            .and_then(|r| r.varint(1));
        out.push(style);
    }
    out
}

/// Chart field 18: `{1: count, 2: {1: index, 2: style ref}*}`, the series' own styles.
fn private_style(body: &Message<'_>, index: usize) -> Option<u64> {
    body.message(18)?
        .repeated_messages(2)
        .find(|e| e.varint(1).and_then(|i| usize::try_from(i).ok()) == Some(index))?
        .message(2)?
        .varint(1)
}

fn solid(fill: Option<&Fill>) -> Option<Color> {
    match fill? {
        Fill::Color(c) => Some(*c),
        Fill::Gradient { stops, .. } => stops.first().map(|(_, c)| *c),
        Fill::Image { .. } => None,
    }
}

/// Fills each series: its private style (field 18) and parents first, then the theme's
/// palette style (field 17, cycled) and parents.
pub(crate) fn paint_series(store: &ObjectStore, body: &Message<'_>, data: &DataMap, chart: &mut Chart) {
    let theme: Vec<u64> = body.repeated_messages(17).filter_map(|r| r.varint(1)).collect();
    for index in 0..chart.series.len() {
        let field = fill_field(chart.series_kind(index));
        let mut chain = style_chain(store, private_style(body, index));
        if !theme.is_empty() {
            chain.extend(style_chain(store, Some(theme[index % theme.len()])));
        }
        let fill_of = |field: u32| {
            chain
                .iter()
                .find_map(|style| crate::iwa_fill::fill(&style.message(BAG_FIELD)?.message(field)?, data))
        };
        let fill = fill_of(field);
        let series = &mut chart.series[index];
        series.color = solid(fill.as_ref()).or_else(|| solid(fill_of(13).as_ref()));
        series.fill = fill;
    }
}
