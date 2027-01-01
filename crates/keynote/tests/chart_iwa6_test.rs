//! Keynote 6+ charts: kind codes, value axis, text styles, lines, legend and value labels
//! (facts: `docs/format/charts.md`, Keynote 6+ section).

mod iwa_chart_deck;

use iwa_chart_deck::{deck, number, stroke, Spec};
use iwork_testkit::ProtoWriter;
use keynote::{open_bytes, AutoRange, Chart, ChartKind, LabelPlace};

fn chart(spec: &Spec) -> Chart {
    open_bytes(deck(spec)).unwrap().slides()[0].charts[0].clone()
}

fn bag(fields: &[(u32, u64)]) -> ProtoWriter {
    let mut b = ProtoWriter::new();
    for (f, v) in fields {
        b.varint(*f, *v);
    }
    b
}

fn spec(kind: u64) -> Spec {
    Spec {
        kind,
        rows: vec![vec![17.0, 26.0, 53.0], vec![55.0, 43.0, 70.0]],
        ..Spec::default()
    }
}

#[test]
fn kind_codes_name_the_plot_and_whether_series_are_stacked() {
    let expected = [
        (1, ChartKind::Column, false),
        (2, ChartKind::Bar, false),
        (3, ChartKind::Line, false),
        (4, ChartKind::Area, false),
        (5, ChartKind::Pie, false),
        (6, ChartKind::Column, true),
        (7, ChartKind::Bar, true),
        (8, ChartKind::Area, true),
        (9, ChartKind::Scatter, false),
        (10, ChartKind::Mixed, false),
        (11, ChartKind::Other(11), false),
    ];
    for (code, kind, stacked) in expected {
        let c = chart(&spec(code));
        assert_eq!((c.kind, c.stacked), (kind, stacked), "code {code}");
    }
    // Mixed: the first series is a line, the second columns (Keynote's default data).
    let mixed = chart(&spec(10));
    assert_eq!(mixed.series_kind(0), ChartKind::Line);
    assert_eq!(mixed.series_kind(1), ChartKind::Column);
}

#[test]
fn the_legend_is_read_only_when_the_non_style_shows_it() {
    assert_eq!(chart(&spec(1)).legend, None);
    let hidden = Spec {
        non_style: bag(&[(20, 0)]),
        ..spec(1)
    };
    assert_eq!(chart(&hidden).legend, None);
    let shown = Spec {
        non_style: bag(&[(20, 1)]),
        ..spec(1)
    };
    // The stored origin is relative to the chart's centre: (100 + 150, 200 + 75) - (0, 40).
    let frame = chart(&shown).legend.unwrap();
    assert_eq!(
        (frame.x, frame.y, frame.width, frame.height),
        (250.0, 235.0, 300.0, 20.0)
    );
}

#[test]
fn the_value_axis_reads_steps_range_and_hidden_labels() {
    let plain = chart(&spec(1));
    assert!(plain.frame_is_plot);
    assert_eq!(plain.value_axis.auto_range, AutoRange::TwoDigits);
    assert_eq!(
        (plain.value_axis.min, plain.value_axis.max, plain.value_axis.steps),
        (None, None, None)
    );
    assert!(!plain.value_axis.hide_labels);
    let mut non_style = bag(&[(5, 8), (11, 0)]);
    non_style.message(17, &number(80_000.0)).message(18, &number(1.0));
    let set = chart(&Spec {
        value_non_style: non_style,
        ..spec(1)
    });
    assert_eq!(set.value_axis.steps, Some(8));
    assert_eq!(set.value_axis.max, Some(80_000.0));
    assert_eq!(set.value_axis.min, Some(1.0));
    assert!(set.value_axis.hide_labels);
}

#[test]
fn text_styles_come_from_the_chart_list_or_the_themes_list() {
    // The chart's own value-axis style names chart paragraph 1 in field 7; its theme parent
    // names theme paragraph 0 in field 8, which wins (the value axis' own label field).
    let c = chart(&Spec {
        value_style: bag(&[(7, 1)]),
        value_theme: bag(&[(7, 1), (8, 0)]),
        category_theme: bag(&[(7, 1)]),
        series_style: bag(&[(82, 1)]),
        paragraphs: vec![(10.0, 0.0), (22.0, 1.0)],
        theme_paragraphs: vec![(34.0, 0.25), (28.0, 0.0)],
        ..spec(1)
    });
    assert_eq!(c.style.labels.size, Some(34.0));
    assert_eq!(c.style.labels.color.map(|k| (k.red * 100.0).round()), Some(25.0));
    assert_eq!(c.style.category_labels.as_ref().and_then(|s| s.size), Some(28.0));
    assert_eq!(c.style.value_labels.size, Some(22.0));
}

#[test]
fn gridlines_and_axis_lines_follow_their_switches() {
    let mut value_theme = bag(&[(25, 1), (28, 1)]);
    value_theme
        .message(4, &stroke(0.2, 1.0))
        .message(23, &stroke(0.7, 0.5));
    let mut category_theme = bag(&[(24, 1), (27, 1)]);
    category_theme
        .message(3, &stroke(0.3, 2.0))
        .message(22, &stroke(0.6, 0.25));
    let shown = chart(&Spec {
        value_theme: value_theme.clone(),
        category_theme: category_theme.clone(),
        ..spec(1)
    });
    let width = |s: &Option<keynote::Stroke>| s.as_ref().map(|s| s.width);
    assert_eq!(width(&shown.style.gridlines), Some(0.5));
    assert_eq!(width(&shown.style.value_axis_line), Some(1.0));
    assert_eq!(width(&shown.style.axis_line), Some(2.0));
    assert_eq!(width(&shown.style.category_gridlines), Some(0.25));
    let hidden = chart(&Spec {
        value_style: bag(&[(25, 0), (28, 0)]),
        category_style: bag(&[(24, 0), (27, 0)]),
        value_theme,
        category_theme,
        ..spec(1)
    });
    assert_eq!(hidden.style.gridlines, None);
    assert_eq!(hidden.style.value_axis_line, None);
    assert_eq!(hidden.style.axis_line, None);
    assert_eq!(hidden.style.category_gridlines, None);
}

#[test]
fn value_labels_are_shown_by_the_series_non_style() {
    let plain = chart(&spec(1));
    assert!(!plain.series[0].value_labels);
    let inside = chart(&Spec {
        series_non_style: Some(bag(&[(39, 1)])),
        ..spec(1)
    });
    assert!(inside.series[0].value_labels);
    assert!(!inside.series[1].value_labels);
    assert_eq!(inside.series[0].label_place, LabelPlace::InsideEnd);
    let thousands = |c: &Chart| c.series[0].label_format.as_ref().map(|f| f.thousands);
    assert_eq!(thousands(&inside), Some(true));
    let mut plain_number = bag(&[(23, 2), (39, 1)]);
    plain_number.message(21, &bag(&[(1, 256), (5, 0)]));
    let middle = chart(&Spec {
        series_non_style: Some(plain_number),
        ..spec(1)
    });
    assert_eq!(middle.series[0].label_place, LabelPlace::Middle);
    assert_eq!(thousands(&middle), Some(false));
}

#[test]
fn middle_value_labels_take_their_own_text_style() {
    let c = chart(&Spec {
        series_non_style: Some(bag(&[(23, 2), (39, 1)])),
        series_theme: bag(&[(82, 0), (152, 1)]),
        theme_paragraphs: vec![(20.0, 0.0), (34.0, 1.0)],
        ..spec(1)
    });
    assert_eq!(c.style.value_labels.size, Some(34.0));
}
