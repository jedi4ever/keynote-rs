//! Locked objects vs libetonyek (ADR 0041): per slide (masters excluded) the number of
//! locked shapes and pictures, against libetonyek's `style:protect: position size` on the
//! styles it sets before drawing them. Files where neither side has one are left out.

use std::path::Path;

use keynote::Presentation;

/// Locked objects per slide as libetonyek prints them; `None` without a trace.
fn theirs(path: &Path) -> Option<Vec<usize>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<usize> = Vec::new();
    let (mut master, mut in_slide) = (false, false);
    for line in trace.lines() {
        let call = line.trim_start();
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startSlide" => {
                slides.push(0);
                in_slide = true;
            }
            "endSlide" => in_slide = false,
            "startMasterSlide" => master = true,
            "endMasterSlide" => master = false,
            "setStyle" if in_slide && !master && call.contains("style:protect: position size") => {
                if let Some(count) = slides.last_mut() {
                    *count += 1;
                }
            }
            _ => {}
        }
    }
    Some(slides)
}

/// `(same, example, pin)`; `None` when neither side has a locked object on a slide.
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let theirs = theirs(path)?;
    let ours: Vec<usize> = deck
        .slides()
        .iter()
        .map(|s| {
            let shapes = s.shapes.iter().filter(|x| x.info.locked).count();
            shapes + s.media.iter().filter(|m| m.info.locked).count()
        })
        .collect();
    if ours.iter().all(|n| *n == 0) && theirs.iter().all(|n| *n == 0) {
        return None;
    }
    let pin = crate::pin::pin(&ours, &theirs);
    if ours == theirs {
        return Some((true, None, pin));
    }
    let index = ours.iter().zip(&theirs).position(|(a, b)| a != b).unwrap_or(0);
    let example = format!(
        "slide {}: ours {:?} libetonyek {:?} locked objects ({} vs {} slides)",
        index + 1,
        ours.get(index),
        theirs.get(index),
        ours.len(),
        theirs.len()
    );
    Some((false, Some(example), pin))
}
