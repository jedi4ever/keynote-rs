//! Shape paths vs libetonyek: per Keynote 2+ deck (masters excluded) every shape's path,
//! as `M x y L x y C ... Z` in whole points on the slide, in drawing order.

use std::path::Path;

use keynote::{PathOp, Presentation};

fn ours(deck: &Presentation) -> Vec<String> {
    let shapes = deck.slides().iter().flat_map(|s| s.shapes.iter());
    shapes
        .map(|shape| {
            let mut out = Vec::new();
            for op in &shape.path {
                out.push(match *op {
                    PathOp::Move(x, y) => format!("M {x:.0} {y:.0}"),
                    PathOp::Line(x, y) => format!("L {x:.0} {y:.0}"),
                    PathOp::Curve(_, _, _, _, x, y) => format!("C {x:.0} {y:.0}"),
                    PathOp::Close => "Z".to_owned(),
                });
            }
            format!("{} [{}]", out.join(" "), shape.kind)
        })
        .collect()
}

fn inches(call: &str, key: &str) -> Option<f64> {
    let start = call.find(&format!("{key}: "))? + key.len() + 2;
    let value = call[start..].split(['i', ',', ')']).next()?;
    value.trim().parse::<f64>().ok().map(|v| v * 72.0)
}

/// Shapes libetonyek printed outside masters; with `keynote_1` also its polylines.
fn theirs(path: &Path, keynote_1: bool) -> Option<Vec<String>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut out = Vec::new();
    let mut master = false;
    for line in trace.lines() {
        let call = line.trim_start();
        if call.starts_with("startMasterSlide") {
            master = true;
        } else if call.starts_with("endMasterSlide") {
            master = false;
        } else if call.starts_with("startTextObject(") && !master {
            // libetonyek draws a painted text box (a shape with text) as a framed text object.
            let painted = !call.contains("draw:fill: none") || call.contains("draw:stroke: solid");
            let frame = ["svg:x", "svg:y", "svg:width", "svg:height"].map(|k| inches(call, k));
            if let (true, [Some(x), Some(y), Some(w), Some(h)]) = (painted, frame) {
                let (r, b) = (x + w, y + h);
                out.push(format!(
                    "M {x:.0} {y:.0} L {r:.0} {y:.0} L {r:.0} {b:.0} L {x:.0} {b:.0} Z"
                ));
            }
        } else if keynote_1 && call.starts_with("drawPolyline(") && !master {
            // Keynote 1 lines (`line tail head`) are printed as polylines.
            let points: Vec<String> = call
                .split("(svg:x: ")
                .skip(1)
                .filter_map(|piece| {
                    let x = piece.split('i').next()?.trim().parse::<f64>().ok()? * 72.0;
                    Some(format!("{x:.0} {:.0}", inches(piece, "svg:y")?))
                })
                .collect();
            let ops: Vec<String> = points
                .iter()
                .enumerate()
                .map(|(i, p)| format!("{} {p}", if i == 0 { 'M' } else { 'L' }))
                .collect();
            out.push(ops.join(" "));
        } else if call.starts_with("drawPath(") && !master {
            let mut ops = Vec::new();
            for action in call.split("(librevenge:path-action: ").skip(1) {
                let kind = action.chars().next().unwrap_or(' ');
                let point = || {
                    Some(format!(
                        "{:.0} {:.0}",
                        inches(action, "svg:x")?,
                        inches(action, "svg:y")?
                    ))
                };
                ops.push(match kind {
                    'Z' => "Z".to_owned(),
                    'M' | 'L' | 'C' => format!("{kind} {}", point().unwrap_or_default()),
                    // Quadratic curves are written as cubics on our side.
                    'Q' => format!("C {}", point().unwrap_or_default()),
                    other => format!("{other}?"),
                });
            }
            out.push(ops.join(" "));
        }
    }
    Some(out)
}

/// `(same, example, pin)`; `None` for decks without shapes on either side or without a trace.
pub(crate) fn compare_deck(deck: &Presentation, path: &Path) -> Option<(bool, Option<String>, String)> {
    let theirs = theirs(path, matches!(deck.generation(), keynote::Generation::Apxl1))?;
    let ours = ours(deck);
    if theirs.is_empty() && ours.is_empty() {
        return None;
    }
    let pin = crate::pin::pin(&ours, &theirs);
    let same = |a: &String, b: &String| close(a.split(" [").next().unwrap_or(""), b);
    if ours.len() == theirs.len() && ours.iter().zip(&theirs).all(|(a, b)| same(a, b)) {
        return Some((true, None, pin));
    }
    let index = ours
        .iter()
        .zip(&theirs)
        .position(|(a, b)| !same(a, b))
        .unwrap_or(ours.len().min(theirs.len()));
    let cut = |s: Option<&String>| s.map(|s| s.chars().take(160).collect::<String>());
    let example = format!(
        "shape {}: ours {:?} libetonyek {:?} ({} vs {} shapes)",
        index + 1,
        cut(ours.get(index)),
        cut(theirs.get(index)),
        ours.len(),
        theirs.len()
    );
    Some((false, Some(example), pin))
}

/// Same operations and points within 1.5 pt (rounding on both sides).
fn close(a: &str, b: &str) -> bool {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.split(' ').collect(), b.split(' ').collect());
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(x, y)| match (x.parse::<f64>(), y.parse::<f64>()) {
                (Ok(x), Ok(y)) => (x - y).abs() <= 1.5,
                _ => x == y,
            })
}
