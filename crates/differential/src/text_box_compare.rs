//! Text box layout vs libetonyek (ADR 0045): per slide (masters excluded) every text object
//! libetonyek starts (`startTextObject`) with its vertical alignment
//! (`draw:textarea-vertical-align`), shrink-to-fit (`style:shrink-to-fit`) and auto-growing
//! height (`draw:auto-grow-height`), each compared only where libetonyek prints it. A text
//! object matches one of ours with the same frame (an auto-growing box of ours stores only
//! its point, so any frame) and the same printed values; we read more text objects than it
//! prints (text in shapes), so ours may hold more. Its `fo:padding-*` (4, 1, 4, 4 pt on the
//! objects it prints them for) matches no stored padding in those files and is not compared.

use std::path::Path;

use keynote::{Presentation, VerticalAlign};

use crate::oracle_geometry::{round_points, Rounded};

/// One text object as libetonyek prints it: frame, alignment, shrink, auto-grow.
type Theirs = (Option<Rounded>, Option<String>, Option<bool>, Option<bool>);
/// One text block of ours: frame, alignment, shrink, auto-growing.
type Ours = (Option<Rounded>, &'static str, bool, bool);

fn value<'c>(call: &'c str, key: &str) -> Option<&'c str> {
    let at = call.find(&format!("{key}: "))? + key.len() + 2;
    call[at..].split([',', ')']).next()
}

fn inches(call: &str, key: &str) -> Option<i64> {
    let number = value(call, key)?.strip_suffix("in")?.parse::<f64>().ok()?;
    #[allow(clippy::cast_possible_truncation)] // four decimals of a slide coordinate
    Some((number * 10_000.0).round() as i64)
}

fn theirs(path: &Path) -> Option<Vec<Vec<Theirs>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut slides: Vec<Vec<Theirs>> = Vec::new();
    let mut master = false;
    for line in trace.lines() {
        let call = line.trim_start();
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startSlide" => slides.push(Vec::new()),
            "startMasterSlide" => master = true,
            "endMasterSlide" => master = false,
            "startTextObject" if !master => {
                let frame = (|| {
                    let x = inches(call, "svg:x")?;
                    Some([
                        x,
                        inches(call, "svg:y")?,
                        inches(call, "svg:width")?,
                        inches(call, "svg:height")?,
                    ])
                })();
                let flag = |key: &str| value(call, key).map(|v| v == "true");
                let vertical = value(call, "draw:textarea-vertical-align").map(str::to_owned);
                let entry = (
                    frame,
                    vertical,
                    flag("style:shrink-to-fit"),
                    flag("draw:auto-grow-height"),
                );
                slides.last_mut()?.push(entry);
            }
            _ => {}
        }
    }
    Some(slides)
}

fn ours(deck: &Presentation) -> Vec<Vec<Ours>> {
    let block = |b: &keynote::TextBlock| {
        let layout = b.layout.unwrap_or_default();
        let vertical = match layout.vertical {
            VerticalAlign::Top => "top",
            VerticalAlign::Middle => "middle",
            VerticalAlign::Bottom => "bottom",
        };
        let frame = b.frame.map(|f| [f.x, f.y, f.width, f.height].map(round_points));
        let auto = b.frame.is_some_and(|f| f.width <= 0.0);
        (frame, vertical, layout.shrink_to_fit, auto)
    };
    deck.slides()
        .iter()
        .map(|s| s.text.iter().map(block).collect())
        .collect()
}

fn matches(ours: &Ours, theirs: &Theirs) -> bool {
    let near = |a: &Rounded, b: &Rounded| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1);
    let frame = ours.3 || matches!((&ours.0, &theirs.0), (Some(a), Some(b)) if near(a, b));
    frame
        && theirs.1.as_deref().is_none_or(|v| v == ours.1)
        && theirs.2.is_none_or(|v| v == ours.2)
        && theirs.3.is_none_or(|v| v == ours.3)
}

/// `(same, example, pin)`; `None` when libetonyek prints no text object layout.
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let theirs = theirs(path)?;
    let printed = |t: &Theirs| t.1.is_some() || t.2.is_some() || t.3.is_some();
    if !theirs.iter().flatten().any(printed) {
        return None;
    }
    let ours = ours(deck);
    let pin = crate::pin::pin(&ours, &theirs);
    if ours.len() != theirs.len() {
        let example = format!("{} slides, libetonyek {}", ours.len(), theirs.len());
        return Some((false, Some(example), pin));
    }
    for (index, (mine, printed)) in ours.iter().zip(&theirs).enumerate() {
        let mut left: Vec<&Ours> = mine.iter().collect();
        for object in printed {
            let Some(found) = left.iter().position(|o| matches(o, object)) else {
                let example = format!("slide {}: libetonyek {object:?}, ours {mine:?}", index + 1);
                return Some((false, Some(example), pin));
            };
            left.remove(found);
        }
    }
    Some((true, None, pin))
}
