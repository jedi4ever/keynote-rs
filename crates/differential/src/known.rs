//! The reviewed list of known differences, `reports/known-differences.toml` (ADR 0036).
//!
//! A small TOML subset: `[[difference]]` tables of one-line `key = "text"` or `key = 12`
//! pairs, `#` comments. Each entry names a fact (a report name), a file (`9/list.key`) and a
//! verdict: `proven` (libetonyek wrong, Keynote's own thumbnail shows what we read; needs
//! `pin`, `ours`, `theirs`, `evidence`) or `open` (cannot be settled yet; needs `why`).

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Verdict {
    Proven,
    Open,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Known {
    pub fact: String,
    pub file: String,
    pub verdict: Verdict,
    /// Both sides' compared output for the file when the entry was reviewed (`pin.rs`).
    pub pin: String,
    /// For counts below file level (table cells): how many of the file's differences.
    pub cells: Option<usize>,
    pub ours: String,
    pub theirs: String,
    /// `evidence` of a proven entry, `why` of an open one.
    pub note: String,
}

/// Reads the list; a missing file is an empty list.
pub(crate) fn load(path: &Path) -> Result<Vec<Known>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text).map_err(|e| format!("{}: {e}", path.display())),
        Err(_) => Ok(Vec::new()),
    }
}

pub(crate) fn parse(text: &str) -> Result<Vec<Known>, String> {
    let mut entries: Vec<Vec<(String, String)>> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == "[[difference]]" {
            entries.push(Vec::new());
            continue;
        }
        let at = || format!("line {}", index + 1);
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("{}: expected key = value", at()))?;
        let value = value_of(value.trim()).ok_or_else(|| format!("{}: bad value", at()))?;
        let entry = entries
            .last_mut()
            .ok_or_else(|| format!("{}: key outside [[difference]]", at()))?;
        entry.push((key.trim().to_owned(), value));
    }
    entries.into_iter().map(|pairs| entry(&pairs)).collect()
}

/// A quoted string (escapes `\"`, `\\`; a `#` comment may follow) or a whole number.
fn value_of(text: &str) -> Option<String> {
    let Some(rest) = text.strip_prefix('"') else {
        let number = text.split('#').next()?.trim();
        return number.parse::<usize>().ok().map(|n| n.to_string());
    };
    let (mut out, mut chars) = (String::new(), rest.chars());
    loop {
        match chars.next()? {
            '\\' => out.push(chars.next()?),
            '"' => break,
            c => out.push(c),
        }
    }
    let tail = chars.as_str().trim();
    (tail.is_empty() || tail.starts_with('#')).then_some(out)
}

fn entry(pairs: &[(String, String)]) -> Result<Known, String> {
    const KEYS: [&str; 9] = [
        "fact", "file", "verdict", "pin", "cells", "ours", "theirs", "evidence", "why",
    ];
    if let Some((key, _)) = pairs.iter().find(|(k, _)| !KEYS.contains(&k.as_str())) {
        return Err(format!("unknown key `{key}`"));
    }
    let get = |key: &str| {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let (fact, file) = (get("fact"), get("file"));
    let verdict = match get("verdict").as_str() {
        "proven" => Verdict::Proven,
        "open" => Verdict::Open,
        other => return Err(format!("{fact} {file}: verdict `{other}` is not proven or open")),
    };
    let needed: &[&str] = match verdict {
        Verdict::Proven => &["fact", "file", "pin", "ours", "theirs", "evidence"],
        Verdict::Open => &["fact", "file", "why"],
    };
    if let Some(missing) = needed.iter().find(|k| get(k).is_empty()) {
        return Err(format!("{fact} {file}: `{missing}` is missing"));
    }
    let note = if verdict == Verdict::Proven {
        get("evidence")
    } else {
        get("why")
    };
    Ok(Known {
        cells: get("cells").parse().ok(),
        pin: get("pin"),
        ours: get("ours"),
        theirs: get("theirs"),
        note,
        fact,
        file,
        verdict,
    })
}

#[cfg(test)]
#[path = "known_tests.rs"]
mod tests;
