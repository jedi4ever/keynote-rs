//! Slide backgrounds vs libetonyek's `startSlide` fill (Keynote 2 onwards):
//! solid colour, gradient (kind + the set of end colours; libetonyek reverses radial ones),
//! picture (data hash) or none.

use std::path::Path;

use keynote::{Color, Fill, GradientKind, Presentation};

use crate::oracle_media::{base64, hash};
use crate::oracle_styles::attribute;

pub(crate) fn hex(c: &Color) -> String {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = |v: f64| (v.clamp(0.0, 1.0) * 256.0 - 0.5).clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", byte(c.red), byte(c.green), byte(c.blue))
}

fn key(fill: Option<&Fill>, deck: &mut Presentation) -> String {
    match fill {
        None => "none".into(),
        Some(Fill::Color(c)) => format!("solid {}", hex(c)),
        Some(Fill::Gradient { kind, stops, .. }) => {
            let mut colors: Vec<String> = [stops.first(), stops.last()]
                .iter()
                .flatten()
                .map(|(_, c)| hex(c))
                .collect();
            colors.sort();
            let kind = if *kind == GradientKind::Radial {
                "radial"
            } else {
                "linear"
            };
            format!("gradient {kind} {}", colors.join(" "))
        }
        // A picture whose data is not in the package (a Keynote 5 theme asset under
        // `Shared/`) is printed as no fill by libetonyek.
        Some(Fill::Image { entry, .. }) => match entry.as_deref().and_then(|e| deck.read_entry(e).ok()) {
            Some(data) => format!("bitmap {}", hash(&data)),
            None if deck.generation() == keynote::Generation::Apxl2 => "none".into(),
            None => format!("bitmap {}", hash(&[])),
        },
    }
}

/// Per slide, the fill libetonyek printed: on `startSlide`; for Keynote 1 (`keynote_1`) it
/// prints the background on the `startMasterSlide` that comes right before each slide.
fn oracle(path: &Path, keynote_1: bool) -> Option<Vec<String>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut out = Vec::new();
    let mut master = None;
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let on_master = keynote_1 && call.starts_with("startMasterSlide");
        if !call.starts_with("startSlide") && !on_master {
            continue;
        }
        let key = match attribute(call, "draw:fill") {
            Some("solid") => format!("solid {}", attribute(call, "draw:fill-color").unwrap_or("")),
            Some("gradient") => {
                let mut colors = [
                    attribute(call, "draw:start-color").unwrap_or(""),
                    attribute(call, "draw:end-color").unwrap_or(""),
                ];
                colors.sort_unstable();
                format!(
                    "gradient {} {}",
                    attribute(call, "draw:style").unwrap_or(""),
                    colors.join(" ")
                )
            }
            Some("bitmap") => format!(
                "bitmap {}",
                hash(&base64(attribute(call, "draw:fill-image").unwrap_or("")))
            ),
            _ => "none".into(),
        };
        if on_master {
            master = Some(key);
            continue;
        }
        out.push(if keynote_1 {
            master.take().unwrap_or(key)
        } else {
            key
        });
    }
    Some(out)
}

/// `None` without a trace; else `(same, every differing slide, pin)`.
pub(crate) fn compare_deck(deck: &mut Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let theirs = oracle(path, deck.generation() == keynote::Generation::Apxl1)?;
    let fills: Vec<Option<Fill>> = deck.slides().iter().map(|s| s.background.clone()).collect();
    let ours: Vec<String> = fills.iter().map(|f| key(f.as_ref(), deck)).collect();
    let pin = crate::pin::pin(&ours, &theirs);
    if ours == theirs {
        return Some((true, None, pin));
    }
    let mut differences: Vec<String> = ours
        .iter()
        .zip(&theirs)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(index, (a, b))| format!("slide {}: ours {a:?} libetonyek {b:?}", index + 1))
        .collect();
    differences.push(format!("({} vs {} slides)", ours.len(), theirs.len()));
    Some((false, Some(differences.join("; ")), pin))
}
