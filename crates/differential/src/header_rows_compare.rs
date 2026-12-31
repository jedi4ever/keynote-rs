//! Table header rows vs libetonyek (ADR 0039): per slide (masters excluded) each table's
//! number of rows printed with `librevenge:is-header-row: true`, in order, against our
//! `TableStyle::header_rows`.

use std::path::Path;

use keynote::Presentation;

/// Header row counts per table, per slide; `None` without a trace.
fn theirs(path: &Path) -> Option<Vec<Vec<usize>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<usize>> = Vec::new();
    let (mut master, mut in_slide) = (false, false);
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startSlide" => {
                slides.push(Vec::new());
                in_slide = true;
            }
            "endSlide" => in_slide = false,
            "startMasterSlide" => master = true,
            "endMasterSlide" => master = false,
            "startTableObject" if in_slide && !master => slides.last_mut()?.push(0),
            "openTableRow" if in_slide && !master && call.contains("librevenge:is-header-row: true") => {
                if let Some(count) = slides.last_mut().and_then(|s| s.last_mut()) {
                    *count += 1;
                }
            }
            _ => {}
        }
    }
    Some(slides)
}

/// `(same, example, pin)`; `None` when neither side has a table, and for Keynote 1, whose
/// tables libetonyek does not print (ADR 0030).
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    if deck.generation() == keynote::Generation::Apxl1 {
        return None;
    }
    let slides = deck.slides();
    let theirs = theirs(path)?;
    let ours: Vec<Vec<usize>> = slides
        .iter()
        .map(|s| s.tables.iter().map(|t| t.style.header_rows).collect())
        .collect();
    if ours.iter().all(Vec::is_empty) && theirs.iter().all(Vec::is_empty) {
        return None;
    }
    let pin = crate::pin::pin(&ours, &theirs);
    if ours == theirs {
        return Some((true, None, pin));
    }
    let index = ours.iter().zip(&theirs).position(|(a, b)| a != b).unwrap_or(0);
    let example = format!(
        "slide {}: ours {:?} libetonyek {:?} ({} vs {} slides)",
        index + 1,
        ours.get(index),
        theirs.get(index),
        ours.len(),
        theirs.len()
    );
    Some((false, Some(example), pin))
}
