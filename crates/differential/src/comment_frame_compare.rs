//! Comment places vs libetonyek (ADR 0043): per slide, the frame of each free note
//! (`startComment` with `svg:x`, `svg:y`, `svg:width`, `svg:height`, inches to four
//! places), order ignored. libetonyek prints a frame for Keynote 4-5 notes only (its
//! Keynote 6+ `startComment()` is bare, it prints no Keynote 3 comments and no comment on
//! an object), so a file is compared when its trace frames a comment.

use std::path::Path;

use keynote::Presentation;

type Frames = Vec<Vec<String>>;

/// `x y width height` in inches, as libetonyek writes them.
fn inches(frame: &keynote::Frame) -> String {
    let i = |v: f64| format!("{:.4}in", v / 72.0);
    format!(
        "{} {} {} {}",
        i(frame.x),
        i(frame.y),
        i(frame.width),
        i(frame.height)
    )
}

/// The value of `key: ` among a call's `key: value` attributes.
fn attribute<'a>(call: &'a str, key: &str) -> Option<&'a str> {
    let inside = call.split_once('(')?.1.strip_suffix(')')?;
    inside
        .split(", ")
        .find_map(|pair| pair.strip_prefix(key)?.strip_prefix(": "))
}

/// Each slide's framed comments as libetonyek prints them; `None` without a trace.
fn theirs(path: &Path) -> Option<Frames> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Frames = Vec::new();
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        if call.starts_with("startSlide") {
            slides.push(Vec::new());
        } else if call.starts_with("startComment") {
            let keys = ["svg:x", "svg:y", "svg:width", "svg:height"];
            let values: Option<Vec<&str>> = keys.iter().map(|k| attribute(call, k)).collect();
            if let (Some(values), Some(slide)) = (values, slides.last_mut()) {
                slide.push(values.join(" "));
            }
        }
    }
    Some(slides)
}

/// `(same, example, pin)`; `None` when the trace frames no comment.
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let mut theirs = theirs(path)?;
    if theirs.iter().all(Vec::is_empty) {
        return None;
    }
    let mut ours: Frames = deck
        .slides()
        .iter()
        .map(|s| {
            let notes = s.comments.iter().filter(|c| c.is_note());
            notes.filter_map(|c| c.frame.as_ref().map(inches)).collect()
        })
        .collect();
    ours.iter_mut().chain(theirs.iter_mut()).for_each(|s| s.sort());
    let pin = crate::pin::pin(&ours, &theirs);
    if ours == theirs {
        return Some((true, None, pin));
    }
    let index = ours.iter().zip(&theirs).position(|(a, b)| a != b).unwrap_or(0);
    let example = format!(
        "slide {}: ours {:?}, libetonyek {:?} ({} vs {} slides)",
        index + 1,
        ours.get(index),
        theirs.get(index),
        ours.len(),
        theirs.len()
    );
    Some((false, Some(example), pin))
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_the_frame_attributes_of_a_comment() {
        let call =
            "startComment(svg:height: 1.5278in, svg:width: 3.7500in, svg:x: 5.1389in, svg:y: 4.4583in)";
        assert_eq!(super::attribute(call, "svg:x"), Some("5.1389in"));
        assert_eq!(super::attribute(call, "svg:height"), Some("1.5278in"));
        assert_eq!(super::attribute("startComment()", "svg:x"), None);
        let frame = keynote::Frame {
            x: 370.0,
            y: 321.0,
            width: 270.0,
            height: 110.0,
        };
        assert_eq!(super::inches(&frame), "5.1389in 4.4583in 3.7500in 1.5278in");
    }
}
