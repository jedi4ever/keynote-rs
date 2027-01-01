//! Axes, lines, legend text and value labels of Keynote 6+ charts (facts:
//! `docs/format/charts.md`, Keynote 6+). Chart field 13 names the value axis styles
//! (5026), 14 their non-styles (5027), 15 the category axis style, 11 the legend style
//! (5024), 18 / 19 the series' own styles (5028) and non-styles (5029).

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::chart::{AutoRange, Chart, LabelPlace};
use crate::iwa_chart_chain::{chain, double, message, varint, Link, Texts};

const AXIS_STYLE: u32 = 5026;
const AXIS_NON_STYLE: u32 = 5027;
const LEGEND_STYLE: u32 = 5024;
const SERIES_STYLE: u32 = 5028;
const SERIES_NON_STYLE: u32 = 5029;

/// The first reference in repeated `field` (`Message::message` gives the last one).
fn first_ref(body: &Message<'_>, field: u32) -> Option<u64> {
    body.repeated_messages(field).next()?.varint(1)
}

/// `{1: count, 2: {1: index, 2: ref}*}`: the entry of series `index` (chart fields 18, 19).
pub(crate) fn series_ref(body: &Message<'_>, field: u32, index: usize) -> Option<u64> {
    body.message(field)?
        .repeated_messages(2)
        .find(|e| e.varint(1).and_then(|i| usize::try_from(i).ok()) == Some(index))?
        .message(2)?
        .varint(1)
}

/// The stroke in `stroke` when switch `show` is on along the chain.
fn line(chain: &[Link<'_>], show: u32, stroke: u32) -> Option<crate::Stroke> {
    (varint(chain, show) == Some(1))
        .then(|| message(chain, stroke))
        .flatten()
        .and_then(|m| crate::iwa_shape::stroke(&m))
}

/// Value axis range and labels, gridlines, axis lines, axis and legend text.
pub(crate) fn read_axes(store: &ObjectStore, body: &Message<'_>, texts: &Texts<'_>, chart: &mut Chart) {
    let axis = &mut chart.value_axis;
    axis.auto_range = AutoRange::TwoDigits;
    let non_style = first_ref(body, 14)
        .and_then(|id| store.get(id).filter(|o| o.type_id() == Some(AXIS_NON_STYLE)))
        .and_then(|o| o.message(0))
        .and_then(|m| m.message(10_000));
    if let Some(bag) = non_style {
        axis.steps = bag
            .varint(5)
            .and_then(|s| u32::try_from(s).ok())
            .filter(|s| *s > 0);
        axis.max = bag.message(17).as_ref().and_then(double);
        axis.min = bag.message(18).as_ref().and_then(double);
        axis.hide_labels = bag.varint(11) == Some(0);
    }
    let value = chain(store, first_ref(body, 13), AXIS_STYLE);
    let category = chain(store, first_ref(body, 15), AXIS_STYLE);
    let style = &mut chart.style;
    style.gridlines = line(&value, 28, 23);
    style.value_axis_line = line(&value, 25, 4);
    style.axis_line = line(&category, 24, 3);
    style.category_gridlines = line(&category, 27, 22);
    if let Some(labels) = texts.style(&value, &[8, 7]) {
        style.labels = labels;
    }
    style.category_labels = texts.style(&category, &[6, 7]);
    let legend = chain(store, first_ref(body, 11), LEGEND_STYLE);
    if let Some(text) = texts.style(&legend, &[2]) {
        style.legend = text;
    }
}

/// Value labels: shown when the series' non-style has 39 = 1; 23 = 2 puts them in the
/// middle of a bar, else inside its end. Their text is series style field 152 in the
/// middle, else 82.
pub(crate) fn read_value_labels(
    store: &ObjectStore,
    body: &Message<'_>,
    texts: &Texts<'_>,
    chart: &mut Chart,
) {
    let theme: Vec<u64> = body.repeated_messages(17).filter_map(|r| r.varint(1)).collect();
    for (index, series) in chart.series.iter_mut().enumerate() {
        let bag = series_ref(body, 19, index)
            .and_then(|id| store.get(id).filter(|o| o.type_id() == Some(SERIES_NON_STYLE)))
            .and_then(|o| o.message(0))
            .and_then(|m| m.message(10_000));
        series.value_labels = bag.as_ref().and_then(|b| b.varint(39)) == Some(1);
        // Number format 21: field 5 = 0 turns digit grouping off (grouped when absent).
        let thousands = bag
            .as_ref()
            .and_then(|b| b.message(21))
            .is_none_or(|f| f.varint(5) != Some(0));
        series.label_format = Some(crate::NumberFormat {
            pattern: "#,##0.##".to_owned(),
            thousands,
            ..crate::NumberFormat::default()
        });
        series.label_place = if bag.and_then(|b| b.varint(23)) == Some(2) {
            LabelPlace::Middle
        } else {
            LabelPlace::InsideEnd
        };
    }
    let mut styles = chain(store, series_ref(body, 18, 0), SERIES_STYLE);
    styles.extend(chain(store, theme.first().copied(), SERIES_STYLE));
    let middle = chart
        .series
        .first()
        .is_some_and(|s| s.label_place == LabelPlace::Middle);
    let fields: &[u32] = if middle { &[152, 82] } else { &[82] };
    if let Some(text) = texts.style(&styles, fields) {
        chart.style.value_labels = text;
    }
}
