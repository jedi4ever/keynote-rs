//! Writes every report, the parity sections and the README table, and gates the counts:
//! plain matches against `min_matches`, the corrected count against `min_corrected`, and no
//! proven entry of `reports/known-differences.toml` may be stale (ADR 0036).

use std::path::Path;

use crate::parity_report::{self, Line};
use crate::rows::Rows;
use crate::{comment_compare, geometry_compare, report, table_report, text_report};

const KNOWN: &str = "reports/known-differences.toml";

/// (report name, title in the README table, unit).
const FACTS: [(&str, &str, &str); 13] = [
    ("slides", "Slide count", "files"),
    ("text", "Slide text and notes", "files"),
    ("tables", "Tables", "files"),
    ("comments", "Comments", "files"),
    ("masters", "Masters", "files"),
    ("geometry", "Geometry", "files"),
    ("styles", "Text styles", "files"),
    ("media", "Pictures and movies", "files"),
    ("backgrounds", "Backgrounds", "files"),
    ("lists", "Lists", "files"),
    ("shapes", "Shapes", "files"),
    ("cell-styles", "Cell fills and borders", "cells"),
    ("characters", "Character effects", "files"),
];

const SHAPES: &str = "Per Keynote 6+ file (masters excluded) every shape's path in whole points, in order.";
const LISTS: &str = "Per file (masters excluded) every list item with a visible label: level and label kind. For Keynote 2-5 files the label of the level above is compared: libetonyek reads the bullet one level off (ADR 0026).";
const CHARACTERS: &str = "Per slide (masters, notes, comments and tables excluded) every run with a character effect: letter spacing, underline, strike-through, outline, shadow, text position, capitals, highlight, language (ADR 0038).";
const BACKGROUNDS: &str = "Keynote 2+ files; per slide the fill kind and its colours (or picture hash).";

/// Writes each fact's report; returns (gate name, summary, plain matches, report name).
fn reports(rows: &Rows) -> Vec<(&'static str, String, usize, &'static str)> {
    let same = |r: &[crate::rows::Named]| r.iter().filter(|r| r.2).count();
    let geometry = rows
        .geometry
        .iter()
        .filter(|r| r.2 == geometry_compare::Verdict::Same);
    let slides = rows.slides.iter().filter(|r| r.matches()).count();
    let mut out = vec![
        (
            "slide-count",
            report::write(Path::new("reports/slides.md"), &rows.slides),
            slides,
            "slides",
        ),
        (
            "slide-text",
            text_report::write(Path::new("reports/text.md"), &rows.text),
            text_report::matches(&rows.text),
            "text",
        ),
        (
            "table",
            table_report::write(Path::new("reports/tables.md"), &rows.tables),
            table_report::matches(&rows.tables),
            "tables",
        ),
        (
            "comment",
            comment_compare::write(Path::new("reports/comments.md"), &rows.comments),
            comment_compare::matches(&rows.comments),
            "comments",
        ),
        (
            "master",
            report::write_masters(Path::new("reports/masters.md"), &rows.masters),
            same(&rows.masters),
            "masters",
        ),
        (
            "geometry",
            report::write_geometry(Path::new("reports/geometry.md"), &rows.geometry),
            geometry.count(),
            "geometry",
        ),
        (
            "style",
            report::write_styles(Path::new("reports/styles.md"), &rows.styles),
            same(&rows.styles),
            "styles",
        ),
        (
            "media",
            crate::media_compare::write(Path::new("reports/media.md"), &rows.media),
            same(&rows.media),
            "media",
        ),
    ];
    let titled = [
        ("shapes", "Shape paths vs libetonyek", SHAPES, &rows.shapes),
        ("lists", "List items vs libetonyek", LISTS, &rows.lists),
        (
            "backgrounds",
            "Slide backgrounds vs libetonyek",
            BACKGROUNDS,
            &rows.backgrounds,
        ),
        (
            "characters",
            "Character effects vs libetonyek",
            CHARACTERS,
            &rows.characters,
        ),
    ];
    for (name, title, about, named) in titled {
        let path = format!("reports/{name}.md");
        let summary = crate::media_compare::write_titled(Path::new(&path), title, about, name, named);
        out.push((name, summary, same(named), name));
    }
    for (name, title, about) in crate::paragraph_report::REPORTS {
        let named = rows.paragraphs.get(name).map_or(&[][..], Vec::as_slice);
        let path = format!("reports/{name}.md");
        let summary = crate::media_compare::write_titled(Path::new(&path), title, about, name, named);
        out.push((name, summary, same(named), name));
    }
    let (cells, same_cells) =
        crate::table_style_compare::write(Path::new("reports/cell-styles.md"), &rows.cell_styles);
    out.push(("cell-style", cells, same_cells, "cell-styles"));
    out
}

/// Every fact with a parity count: the older ones, then paragraph layout (ADR 0039).
fn facts() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str)> {
    FACTS.iter().chain(crate::paragraph_report::PARITY.iter())
}

/// Writes every report; `false` if any count is below its baseline or the list is stale.
pub(crate) fn write_and_gate(rows: &Rows) -> bool {
    let mut ok = true;
    for (what, summary, matches, name) in reports(rows) {
        ok &= crate::gate::gate(what, &summary, matches, &format!("reports/{name}-baseline.txt"));
    }
    let known = match crate::known::load(Path::new(KNOWN)) {
        Ok(known) => known,
        Err(error) => {
            eprintln!("differential: {error}");
            return false;
        }
    };
    if let Some(stray) = known.iter().find(|k| !facts().any(|(name, ..)| *name == k.fact)) {
        eprintln!(
            "differential: {KNOWN}: unknown fact `{}` ({})",
            stray.fact, stray.file
        );
        ok = false;
    }
    let mut lines = Vec::new();
    for &(name, title, unit) in facts() {
        let results = rows.results.get(name).map_or(&[][..], Vec::as_slice);
        let tally = crate::parity::tally(name, results, &known);
        let path = format!("reports/{name}.md");
        parity_report::insert(Path::new(&path), &parity_report::section(&tally, unit));
        println!(
            "  {name}: {} match, {} libetonyek proven wrong, {} of {} corrected, {} open",
            tally.matches,
            tally.proven,
            tally.corrected(),
            tally.total,
            tally.total - tally.corrected()
        );
        ok &= parity_report::gate(name, &tally, &format!("reports/{name}-baseline.txt"));
        let (matches, proven, total) = (tally.matches, tally.proven, tally.total);
        lines.push(Line {
            title,
            report: name,
            unit,
            matches,
            proven,
            total,
        });
    }
    parity_report::update_readme(Path::new("README.md"), &parity_report::table(&lines));
    ok
}
