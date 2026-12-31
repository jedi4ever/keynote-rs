//! Writes the parity numbers (ADR 0036): a section at the top of every fact's report, the
//! table in `README.md` between `<!-- parity:start -->` and `<!-- parity:end -->`, and the
//! gate on `min_corrected N` in the fact's baseline.

use std::fmt::Write;
use std::path::Path;

use crate::parity::Tally;

/// One fact's line of the README table.
pub(crate) struct Line {
    pub title: &'static str,
    pub report: &'static str,
    pub unit: &'static str,
    pub matches: usize,
    pub proven: usize,
    pub total: usize,
}

fn one_line(text: &str) -> String {
    text.replace('|', "/").replace('\n', " ")
}

/// The Markdown section for one fact.
pub(crate) fn section(tally: &Tally, unit: &str) -> String {
    let mut out = String::from("## Parity\n\n");
    out.push_str("| Matches libetonyek | libetonyek proven wrong | Corrected | Still open |\n");
    out.push_str("| --- | --- | --- | --- |\n");
    let open = tally.total - tally.corrected();
    let (matches, proven, corrected, total) = (tally.matches, tally.proven, tally.corrected(), tally.total);
    let _ = writeln!(
        out,
        "| {matches} | {proven} | {corrected} of {total} {unit} | {open} |\n"
    );
    out.push_str("*Proven wrong* only where Keynote's own thumbnail or preview in the deck shows ");
    out.push_str("what we read; each entry is in `reports/known-differences.toml`, pinned to both ");
    out.push_str("sides' compared output of the file (a change on either side makes it open again).\n");
    if !tally.proven_entries.is_empty() {
        out.push_str("\n### libetonyek proven wrong\n\n");
        for (known, result) in &tally.proven_entries {
            let cells = known.cells.map(|n| format!(" ({n} {unit})")).unwrap_or_default();
            let _ = writeln!(
                out,
                "- {}{cells}: ours {}; libetonyek {}. Evidence: {}",
                result.file,
                one_line(&known.ours),
                one_line(&known.theirs),
                one_line(&known.note)
            );
        }
    }
    if !tally.open.is_empty() {
        out.push_str("\n### Still open\n\n");
        for open in &tally.open {
            let example: String = open.result.example.chars().take(300).collect();
            let why = open
                .why
                .as_deref()
                .map_or("not classified yet".to_owned(), one_line);
            let units = if unit == "files" {
                String::new()
            } else {
                format!(" ({} {unit})", open.units)
            };
            let _ = writeln!(
                out,
                "- {}{units}, pin `{}`: {}. Why open: {why}",
                open.result.file,
                open.result.pin,
                one_line(&example)
            );
        }
    }
    out.push('\n');
    out
}

/// Puts `section` into the report at `path`, after its introduction (the first paragraph
/// after the title).
pub(crate) fn insert(path: &Path, section: &str) {
    let Ok(report) = std::fs::read_to_string(path) else {
        return;
    };
    let title_end = report.find("\n\n").map_or(report.len(), |i| i + 2);
    let intro_end = report[title_end..]
        .find("\n\n")
        .map_or(report.len(), |i| title_end + i + 2);
    let mut out = report[..intro_end].to_owned();
    out.push_str(section);
    out.push_str(&report[intro_end..]);
    let _ = std::fs::write(path, out);
}

/// The README table of every fact.
pub(crate) fn table(lines: &[Line]) -> String {
    let mut out =
        String::from("| Fact | Matches libetonyek | libetonyek proven wrong | Corrected | Still open |\n");
    out.push_str("| --- | --- | --- | --- | --- |\n");
    for l in lines {
        let _ = writeln!(
            out,
            "| [{}](reports/{}.md) | {} | {} | {} of {} {} | {} |",
            l.title,
            l.report,
            l.matches,
            l.proven,
            l.matches + l.proven,
            l.total,
            l.unit,
            l.total - l.matches - l.proven
        );
    }
    out
}

/// Replaces the text between the parity markers of `README.md`, if it has them.
pub(crate) fn update_readme(path: &Path, table: &str) {
    const START: &str = "<!-- parity:start -->\n";
    const END: &str = "<!-- parity:end -->";
    let Ok(readme) = std::fs::read_to_string(path) else {
        return;
    };
    let (Some(start), Some(end)) = (readme.find(START), readme.find(END)) else {
        return;
    };
    if end < start {
        return;
    }
    let updated = format!("{}{START}{table}{}", &readme[..start], &readme[end..]);
    if updated != readme {
        let _ = std::fs::write(path, updated);
    }
}

/// `min_corrected N` from a baseline file.
pub(crate) fn min_corrected(text: &str) -> Option<usize> {
    text.lines()
        .find_map(|l| l.strip_prefix("min_corrected "))
        .and_then(|n| n.trim().parse().ok())
}

/// `false` (with a message) when a proven entry went stale or the corrected count fell
/// below `min_corrected` in `baseline`.
pub(crate) fn gate(fact: &str, tally: &Tally, baseline: &str) -> bool {
    let mut ok = true;
    for stale in &tally.stale {
        eprintln!("differential: {stale}");
        ok = false;
    }
    let minimum = std::fs::read_to_string(baseline)
        .ok()
        .and_then(|t| min_corrected(&t));
    if let Some(minimum) = minimum.filter(|m| tally.corrected() < *m) {
        eprintln!(
            "differential: {fact}: {} corrected, below the baseline of {minimum} ({baseline})",
            tally.corrected()
        );
        ok = false;
    }
    ok
}
