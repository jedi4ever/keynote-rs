//! A chart in Markdown: its data as a table, categories across, one row per series.

use std::fmt::Write;

use keynote::{Chart, ChartKind};

use crate::chart_scale::number_label;

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn values(values: &[Option<f64>]) -> Vec<String> {
    values
        .iter()
        .map(|v| v.map(number_label).unwrap_or_default())
        .collect()
}

pub(crate) fn chart_markdown(chart: &Chart, out: &mut String) {
    if let Some(title) = &chart.title {
        let _ = writeln!(out, "Chart: {}\n", cell(title));
    }
    let header: Vec<String> = chart.categories.iter().map(|c| cell(c)).collect();
    let _ = writeln!(out, "| Chart | {} |", header.join(" | "));
    let _ = writeln!(out, "|{}", " --- |".repeat(header.len() + 1));
    for series in &chart.series {
        let name = cell(&series.name);
        if chart.kind == ChartKind::Scatter {
            let _ = writeln!(out, "| {name} (x) | {} |", values(&series.x_values).join(" | "));
            let _ = writeln!(out, "| {name} (y) | {} |", values(&series.values).join(" | "));
        } else {
            let _ = writeln!(out, "| {name} | {} |", values(&series.values).join(" | "));
        }
    }
    out.push('\n');
}
