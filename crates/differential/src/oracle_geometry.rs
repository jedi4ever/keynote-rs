//! Slide sizes and object frames libetonyek printed (`svg:x/y/width/height` in inches).

use std::path::Path;

/// A frame or size in hundredths of a point-free unit: libetonyek's inches times 10 000.
pub(crate) type Rounded = [i64; 4];

#[derive(Default)]
pub(crate) struct OracleGeometry {
    /// `[width, height, 0, 0]` of each slide.
    pub sizes: Vec<Rounded>,
    /// Per slide, text-object frames `[x, y, width, height]`.
    pub text: Vec<Vec<Rounded>>,
    /// Per slide, table frames.
    pub tables: Vec<Vec<Rounded>>,
}

fn inches(call: &str, key: &str) -> Option<i64> {
    let at = call.find(&format!("{key}: "))? + key.len() + 2;
    let value = call[at..].split("in").next()?;
    #[allow(clippy::cast_possible_truncation)] // four decimals of a slide coordinate
    value.parse::<f64>().ok().map(|v| (v * 10_000.0).round() as i64)
}

fn frame(call: &str) -> Option<Rounded> {
    Some([
        inches(call, "svg:x")?,
        inches(call, "svg:y")?,
        inches(call, "svg:width")?,
        inches(call, "svg:height")?,
    ])
}

pub(crate) fn oracle_geometry(path: &Path) -> Option<OracleGeometry> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    let trace = std::fs::read_to_string(raw).ok()?;
    let mut out = OracleGeometry::default();
    let mut in_master = false;
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        let name = call.split(['(', ' ']).next().unwrap_or("");
        match name {
            "startMasterSlide" => in_master = true,
            "endMasterSlide" => in_master = false,
            "startSlide" => {
                let size = [
                    inches(call, "svg:width").unwrap_or(0),
                    inches(call, "svg:height").unwrap_or(0),
                    0,
                    0,
                ];
                out.sizes.push(size);
                out.text.push(Vec::new());
                out.tables.push(Vec::new());
            }
            "startTextObject" if !in_master => out.text.last_mut()?.extend(frame(call)),
            "startTableObject" if !in_master => out.tables.last_mut()?.extend(frame(call)),
            _ => {}
        }
    }
    Some(out)
}

/// Points to libetonyek's rounded inches.
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn round_points(points: f64) -> i64 {
    // libetonyek formats with printf("%.4f"), i.e. rounding the inch value.
    (points / 72.0 * 10_000.0).round() as i64
}
