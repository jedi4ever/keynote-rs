//! Per fact: files (or cells) matching libetonyek, those where libetonyek is proven wrong by
//! a pinned entry of `reports/known-differences.toml`, the corrected total and what is still
//! open (ADR 0036). An entry counts only while the file's pin is the one it recorded.

use std::path::Path;

use crate::known::{Known, Verdict};

/// One compared file of one fact.
#[derive(Debug, Clone)]
pub(crate) struct FileResult {
    /// `folder/name`, e.g. `9/list.key`.
    pub file: String,
    /// Matching units (1 or 0 for a file; cells for cell styles) of `total`.
    pub same: usize,
    pub total: usize,
    pub pin: String,
    pub example: String,
}

impl FileResult {
    /// A file-level result.
    pub(crate) fn file(folder: &str, path: &Path, same: bool, pin: String, example: Option<&str>) -> Self {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        FileResult {
            file: format!("{folder}/{name}"),
            same: usize::from(same),
            total: 1,
            pin,
            example: example.unwrap_or_default().to_owned(),
        }
    }
}

/// A differing file and what the list says about it.
pub(crate) struct Open<'a> {
    pub result: &'a FileResult,
    /// Units of this file still open.
    pub units: usize,
    /// The `open` entry's reason, or why a `proven` entry no longer applies.
    pub why: Option<String>,
}

#[derive(Default)]
pub(crate) struct Tally<'a> {
    pub matches: usize,
    pub proven: usize,
    pub total: usize,
    pub proven_entries: Vec<(&'a Known, &'a FileResult)>,
    pub open: Vec<Open<'a>>,
    /// Proven entries that no longer apply: the gate fails on them.
    pub stale: Vec<String>,
}

impl Tally<'_> {
    pub(crate) fn corrected(&self) -> usize {
        self.matches + self.proven
    }
}

pub(crate) fn tally<'a>(fact: &str, results: &'a [FileResult], known: &'a [Known]) -> Tally<'a> {
    let mut tally = Tally {
        matches: results.iter().map(|r| r.same).sum(),
        total: results.iter().map(|r| r.total).sum(),
        ..Tally::default()
    };
    let entry = |file: &str, verdict: Verdict| {
        known
            .iter()
            .find(|k| k.fact == fact && k.file == file && k.verdict == verdict)
    };
    for result in results.iter().filter(|r| r.same < r.total) {
        let differing = result.total - result.same;
        let open_note = entry(&result.file, Verdict::Open).map(|k| k.note.clone());
        let Some(proven) = entry(&result.file, Verdict::Proven) else {
            tally.open.push(Open {
                result,
                units: differing,
                why: open_note,
            });
            continue;
        };
        let units = proven.cells.unwrap_or(1);
        if proven.pin != result.pin || units > differing {
            let why = format!(
                "{fact} {}: the proven entry no longer applies (pin {} recorded, now {}; {units} of {differing} units)",
                result.file, proven.pin, result.pin
            );
            tally.stale.push(why.clone());
            tally.open.push(Open {
                result,
                units: differing,
                why: Some(why),
            });
            continue;
        }
        tally.proven += units;
        tally.proven_entries.push((proven, result));
        if units < differing {
            tally.open.push(Open {
                result,
                units: differing - units,
                why: open_note,
            });
        }
    }
    let differing = |file: &str| results.iter().any(|r| r.file == file && r.same < r.total);
    for stale in known
        .iter()
        .filter(|k| k.fact == fact && k.verdict == Verdict::Proven && !differing(&k.file))
    {
        tally.stale.push(format!(
            "{fact} {}: proven entry, but the file no longer differs (or is not compared)",
            stale.file
        ));
    }
    tally
}

#[cfg(test)]
#[path = "parity_tests.rs"]
mod tests;
