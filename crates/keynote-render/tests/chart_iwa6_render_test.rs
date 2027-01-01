//! Keynote 6+ charts drawn as Keynote's thumbnails show them: automatic value range,
//! hidden legend and axis labels, value labels inside the bars, gridlines and axis lines.

#[path = "../../keynote/tests/iwa_chart_deck/mod.rs"]
mod iwa_chart_deck;

use iwa_chart_deck::{deck, stroke, Spec};
use iwork_testkit::ProtoWriter;
use keynote_render::prelude::*;

fn html(spec: &Spec) -> String {
    let deck = open_bytes(deck(spec)).unwrap();
    keynote_render::slide_html(&deck, 0, &|e: &str| format!("media/{e}"))
}

fn bag(fields: &[(u32, u64)]) -> ProtoWriter {
    let mut b = ProtoWriter::new();
    for (f, v) in fields {
        b.varint(*f, *v);
    }
    b
}

fn spec(rows: Vec<Vec<f64>>) -> Spec {
    Spec {
        kind: 1,
        rows,
        ..Spec::default()
    }
}

/// The text of every `<text>` element, in order.
fn texts(html: &str) -> Vec<String> {
    html.split("<text ")
        .skip(1)
        .filter_map(|t| Some(t.split_once('>')?.1.split_once("</text>")?.0.to_owned()))
        .collect()
}

#[test]
fn the_automatic_range_rounds_the_step_to_a_quarter_or_a_half() {
    // w0017 slide 45: highest value 25,103 -> 0 to 26000 in steps of 6500.
    let page = html(&spec(vec![vec![25_103.0, 16_780.0, 7_738.0]]));
    let labels = texts(&page);
    for tick in ["0", "6500", "13000", "19500", "26000"] {
        assert!(labels.iter().any(|t| t == tick), "{tick}: {labels:?}");
    }
    // 2,285 -> 2400 (steps of 600); 96 -> 100 (25); 4.9 -> 5 (1.25).
    for (high, top) in [(2_285.0, "2400"), (96.0, "100"), (4.9, "5")] {
        let labels = texts(&html(&spec(vec![vec![high, 1.0, 1.0]])));
        assert_eq!(
            labels.iter().filter(|t| *t == top).count(),
            1,
            "{high}: {labels:?}"
        );
    }
}

#[test]
fn hidden_legend_and_axis_labels_are_not_drawn() {
    let page = html(&Spec {
        value_non_style: bag(&[(11, 0)]),
        ..spec(vec![vec![17.0, 26.0, 53.0]])
    });
    let labels = texts(&page);
    assert_eq!(labels, ["April", "May", "June"], "{page}");
}

#[test]
fn value_labels_sit_inside_the_bar_end_in_their_own_style() {
    let page = html(&Spec {
        series_non_style: Some(bag(&[(39, 1)])),
        series_style: bag(&[(82, 0)]),
        paragraphs: vec![(22.0, 1.0)],
        value_non_style: bag(&[(11, 0)]),
        ..spec(vec![vec![100.0, 50.0, 25.0]])
    });
    // The 100 bar reaches the top of the plot: its label is drawn below that top, inside.
    let label = page
        .split("<text ")
        .find(|t| t.contains(">100</text>"))
        .expect("label 100");
    assert!(label.contains("font-size=\"22\""), "{label}");
    let y: f64 = label
        .split("y=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    let bar = page.split("<rect ").nth(1).unwrap();
    let top: f64 = bar
        .split("y=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(y > top + 11.0, "label baseline {y} vs bar top {top}");
}

#[test]
fn gridlines_and_axis_lines_are_drawn_when_switched_on() {
    let lines = |spec: &Spec| html(spec).matches("<line ").count();
    let plain = spec(vec![vec![17.0, 26.0, 53.0]]);
    assert_eq!(lines(&plain), 0);
    let mut value_theme = bag(&[(25, 1), (28, 1)]);
    value_theme
        .message(4, &stroke(0.2, 1.0))
        .message(23, &stroke(0.7, 0.5));
    let mut category_theme = bag(&[(24, 1), (27, 1)]);
    category_theme
        .message(3, &stroke(0.3, 1.0))
        .message(22, &stroke(0.6, 0.5));
    // Five gridlines (four steps), the value axis line, the category axis line and four
    // lines between and beside the three categories.
    let shown = Spec {
        value_theme,
        category_theme,
        ..spec(vec![vec![17.0, 26.0, 53.0]])
    };
    assert_eq!(lines(&shown), 5 + 1 + 1 + 4);
    // Keynote 6+'s frame is the plot area: gridlines run from its left edge to its right.
    assert!(html(&shown).contains("<line x1=\"0.00\" y1=\"150.00\" x2=\"300.00\" y2=\"150.00\""));
}

#[test]
fn a_legend_taller_than_two_lines_lists_its_entries_one_below_the_other() {
    let page = html(&Spec {
        non_style: bag(&[(20, 1)]),
        legend: Some((170.0, -75.0, 100.0, 80.0)),
        ..spec(vec![vec![17.0, 26.0, 53.0], vec![55.0, 43.0, 70.0]])
    });
    let swatches: Vec<&str> = page
        .split("<rect ")
        .skip(1)
        .filter(|r| r.contains("height=\"10.20\""))
        .collect();
    assert_eq!(swatches.len(), 2, "{page}");
    let attr = |r: &str, a: &str| {
        r.split(&format!("{a}=\""))
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .to_owned()
    };
    assert_eq!(attr(swatches[0], "x"), attr(swatches[1], "x"));
    assert_ne!(attr(swatches[0], "y"), attr(swatches[1], "y"));
}
