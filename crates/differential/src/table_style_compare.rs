//! Table cell fills and borders vs libetonyek's `openTableCell` (`fo:background-color`,
//! `fo:border-top` ... as `WIDTHpt STYLE #rrggbb`). libetonyek prints only a cell's own
//! borders, so a cell matches when its fill matches and every border libetonyek prints is
//! ours too. Files where libetonyek prints no cell fill or border are left out.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use keynote::{Fill, Slide, Stroke, Table};

use crate::oracle_styles::attribute;

/// Per file: folder, path, matching cells, compared cells, every differing cell, pin.
pub(crate) type CellStyleRow = (String, PathBuf, usize, usize, Vec<String>, String);

const SIDES: [&str; 4] = ["top", "right", "bottom", "left"];

/// Per slide, per table, per cell in trace order: background and the printed borders.
type OracleCells = Vec<Vec<Vec<(String, Vec<(usize, String)>)>>>;

fn oracle(path: &Path) -> Option<OracleCells> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: OracleCells = Vec::new();
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        if call.starts_with("startSlide") {
            slides.push(Vec::new());
        } else if call.starts_with("startTableObject") {
            slides.last_mut()?.push(Vec::new());
        } else if call.starts_with("openTableCell") || call.starts_with("insertCoveredTableCell") {
            let fill = attribute(call, "fo:background-color")
                .unwrap_or("none")
                .to_owned();
            let borders = SIDES
                .iter()
                .enumerate()
                .filter_map(|(i, side)| Some((i, attribute(call, &format!("fo:border-{side}"))?.to_owned())))
                .collect();
            slides.last_mut()?.last_mut()?.push((fill, borders));
        }
    }
    Some(slides)
}

fn fill_key(fill: Option<&Fill>) -> String {
    match fill {
        None => "none".into(),
        Some(Fill::Color(c)) => crate::background_compare::hex(c),
        Some(Fill::Gradient { .. }) => "gradient".into(),
        Some(Fill::Image { .. }) => "picture".into(),
    }
}

/// libetonyek's border text: width with six decimals, solid / dashed / dotted, colour.
fn border_key(stroke: Option<&Stroke>) -> String {
    let Some(s) = stroke else {
        return "none".into();
    };
    let style = match s.dashes.first() {
        None => "solid",
        Some(d) if *d < 0.5 => "dotted",
        Some(_) => "dashed",
    };
    format!(
        "{:.6}pt {style} {}",
        s.width,
        crate::background_compare::hex(&s.color)
    )
}

fn our_border(table: &Table, row: usize, column: usize, side: usize) -> Option<&Stroke> {
    let lines = table.style.lines.as_ref()?;
    match side {
        0 => lines.horizontal(row, column),
        1 => lines.vertical(column + 1, row),
        2 => lines.horizontal(row + 1, column),
        _ => lines.vertical(column, row),
    }
}

/// `None` without a trace or without any printed fill or border.
pub(crate) fn compare_deck(slides: &[Slide], folder: &str, path: &Path) -> Option<CellStyleRow> {
    let theirs = oracle(path)?;
    let printed = theirs
        .iter()
        .flatten()
        .flatten()
        .any(|(f, b)| f != "none" || !b.is_empty());
    if !printed {
        return None;
    }
    let (mut same, mut total, mut differences) = (0, 0, Vec::new());
    let mut pin = crate::pin::Pin::default();
    for (index, (slide, tables)) in slides.iter().zip(&theirs).enumerate() {
        for (table, cells) in slide.tables.iter().zip(tables) {
            for (at, (fill, borders)) in cells.iter().enumerate() {
                let (row, column) = (at / table.columns.max(1), at % table.columns.max(1));
                let Some(cell) = table.cell(row, column) else {
                    continue;
                };
                total += 1;
                let ours = fill_key(cell.fill.as_ref());
                let mine: Vec<String> = borders
                    .iter()
                    .map(|(side, _)| border_key(our_border(table, row, column, *side)))
                    .collect();
                pin.add(&(index, row, column, &ours, &mine, fill, borders));
                let border_diff = borders.iter().zip(&mine).find(|((_, text), mine)| *mine != text);
                if ours == *fill && border_diff.is_none() {
                    same += 1;
                    continue;
                }
                let mut text = format!(
                    "slide {} cell ({row}, {column}): fill {ours} vs {fill}",
                    index + 1
                );
                if let Some(((side, theirs), mine)) = border_diff {
                    let _ = write!(text, "; {} {mine} vs {theirs}", SIDES[*side]);
                }
                differences.push(text);
            }
        }
    }
    let row = (folder.to_owned(), path.to_path_buf(), same, total, differences);
    Some((row.0, row.1, row.2, row.3, row.4, pin.finish()))
}

/// Writes `reports/cell-styles.md`; returns the summary and the matching cell count.
pub(crate) fn write(path: &Path, rows: &[CellStyleRow]) -> (String, usize) {
    let mut out =
        String::from("# Table cell fills and borders vs libetonyek\n\nGenerated by `make differential`. ");
    out.push_str("Files where libetonyek prints a cell fill or border; a cell matches when its fill and ");
    out.push_str("every border libetonyek prints are ours too (ours vs libetonyek below).\n\n");
    out.push_str("| File | Same cells | Cells |\n| --- | --- | --- |\n");
    for (folder, file, same, total, ..) in rows {
        let _ = writeln!(out, "| {folder}/{} | {same} | {total} |", name(file));
    }
    out.push_str("\n## Differing cells\n");
    for (folder, file, _, _, differences, _) in rows.iter().filter(|r| !r.4.is_empty()) {
        let _ = write!(out, "\n### {folder}/{}\n\n", name(file));
        for difference in differences {
            let _ = writeln!(out, "- {difference}");
        }
    }
    let _ = std::fs::write(path, out);
    let same: usize = rows.iter().map(|r| r.2).sum();
    let total: usize = rows.iter().map(|r| r.3).sum();
    (
        format!("cell styles: {same}/{total} table cells match libetonyek's fills and borders"),
        same,
    )
}

fn name(file: &Path) -> String {
    file.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
