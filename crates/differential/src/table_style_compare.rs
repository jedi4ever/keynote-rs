//! Table cell fills and borders vs libetonyek's `openTableCell` (`fo:background-color`,
//! `fo:border-top` ... as `WIDTHpt STYLE #rrggbb`). libetonyek prints only a cell's own
//! borders, so a cell matches when its fill matches and every border libetonyek prints is
//! ours too. Files where libetonyek prints no cell fill or border are left out.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use keynote::{Fill, Slide, Stroke, Table};

use crate::oracle_styles::attribute;

/// Per file: folder, path, matching cells, compared cells, first difference.
pub(crate) type CellStyleRow = (String, PathBuf, usize, usize, Option<String>);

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
    let (mut same, mut total, mut example) = (0, 0, None);
    for (index, (slide, tables)) in slides.iter().zip(&theirs).enumerate() {
        for (table, cells) in slide.tables.iter().zip(tables) {
            for (at, (fill, borders)) in cells.iter().enumerate() {
                let (row, column) = (at / table.columns.max(1), at % table.columns.max(1));
                let Some(cell) = table.cell(row, column) else {
                    continue;
                };
                total += 1;
                let ours = fill_key(cell.fill.as_ref());
                let border_diff = borders
                    .iter()
                    .find(|(side, text)| border_key(our_border(table, row, column, *side)) != *text);
                if ours == *fill && border_diff.is_none() {
                    same += 1;
                } else if example.is_none() {
                    let mut text = format!(
                        "slide {} cell ({row}, {column}): fill {ours} vs {fill}",
                        index + 1
                    );
                    if let Some((side, theirs)) = border_diff {
                        let mine = border_key(our_border(table, row, column, *side));
                        let _ = write!(text, "; {} {mine} vs {theirs}", SIDES[*side]);
                    }
                    example = Some(text);
                }
            }
        }
    }
    Some((folder.to_owned(), path.to_path_buf(), same, total, example))
}

/// Writes `reports/cell-styles.md`; returns the summary and the matching cell count.
pub(crate) fn write(path: &Path, rows: &[CellStyleRow]) -> (String, usize) {
    let mut out =
        String::from("# Table cell fills and borders vs libetonyek\n\nGenerated by `make differential`. ");
    out.push_str("Files where libetonyek prints a cell fill or border; a cell matches when its fill and ");
    out.push_str("every border libetonyek prints are ours too. Known differences: libetonyek bands the ");
    out.push_str("first body row, Keynote the second (see `docs/learnings/upstream-issues.md`); ");
    out.push_str("libetonyek prints no picture fills.\n\n| File | Same cells | Cells | First difference |\n| --- | --- | --- | --- |\n");
    for (folder, file, same, total, example) in rows {
        let name = file
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "| {folder}/{name} | {same} | {total} | {} |",
            example.as_deref().unwrap_or("")
        );
    }
    let _ = std::fs::write(path, out);
    let same: usize = rows.iter().map(|r| r.2).sum();
    let total: usize = rows.iter().map(|r| r.3).sum();
    (
        format!("cell styles: {same}/{total} table cells match libetonyek's fills and borders"),
        same,
    )
}
