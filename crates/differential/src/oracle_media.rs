//! Pictures and movies libetonyek printed on slides: `drawGraphicObject` with
//! `librevenge:mime-type`, `office:binary-data` (base64) and `svg:x/y/width/height`.

use std::path::Path;

use crate::oracle_geometry::Rounded;
use crate::oracle_styles::attribute;

/// `(mime type, frame, data hash)`.
pub(crate) type MediaKey = (String, Rounded, u64);

fn inches(call: &str, key: &str) -> i64 {
    #[allow(clippy::cast_possible_truncation)]
    let value = attribute(call, key)
        .and_then(|v| v.strip_suffix("in")?.parse::<f64>().ok())
        .map(|v| (v * 10_000.0).round() as i64);
    value.unwrap_or(i64::MIN)
}

/// FNV-1a, enough to tell pictures apart.
pub(crate) fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

pub(crate) fn base64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let (mut out, mut buffer, mut bits) = (Vec::new(), 0u32, 0u32);
    for v in text.bytes().filter_map(value) {
        buffer = (buffer << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            #[allow(clippy::cast_possible_truncation)]
            out.push((buffer >> bits) as u8);
        }
    }
    out
}

/// Media per slide (outside masters); `None` without a trace.
pub(crate) fn oracle_media(path: &Path) -> Option<Vec<Vec<MediaKey>>> {
    let mut raw = path.as_os_str().to_owned();
    raw.push(".raw");
    parse(&std::fs::read_to_string(raw).ok()?)
}

/// Media per slide (outside masters) of one trace.
fn parse(trace: &str) -> Option<Vec<Vec<MediaKey>>> {
    let mut slides: Vec<Vec<MediaKey>> = Vec::new();
    let mut in_master = false;
    for line in trace.lines() {
        let call = line.trim_start();
        let call = call.strip_prefix("RawPainter::").unwrap_or(call);
        if call.starts_with("startMasterSlide") {
            in_master = true;
        } else if call.starts_with("endMasterSlide") {
            in_master = false;
        } else if call.starts_with("startSlide") {
            slides.push(Vec::new());
        } else if call.starts_with("drawGraphicObject") && !in_master {
            // The 2013 trace format writes the key as `libwpg:mime-type`.
            let mime = attribute(call, "librevenge:mime-type")
                .or_else(|| attribute(call, "libwpg:mime-type"))
                .unwrap_or("")
                .to_owned();
            let data = attribute(call, "office:binary-data")
                .map(base64)
                .unwrap_or_default();
            let frame = [
                inches(call, "svg:x"),
                inches(call, "svg:y"),
                inches(call, "svg:width"),
                inches(call, "svg:height"),
            ];
            slides.last_mut()?.push((mime, frame, hash(&data)));
        }
    }
    Some(slides)
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn reads_the_mime_type_of_old_traces() {
        // The 2013 trace format (corpus 5/media.key.raw) names the key `libwpg:mime-type`.
        let trace = "RawPainter::startSlide(svg:height: 10.6667in, svg:width: 14.2222in)\n\
RawPainter::drawGraphicObject (libwpg:mime-type: image/png, svg:height: 2.4306in, svg:width: 2.4306in, \
svg:x: 6.0091in, svg:y: 4.2314in)\nRawPainter::endSlide\n";
        let slides = parse(trace).expect("a trace");
        assert_eq!(slides[0][0].0, "image/png");
        assert_eq!(slides[0][0].1, [60091, 42314, 24306, 24306]);
    }

    #[test]
    fn reads_the_mime_type_of_current_traces() {
        let trace = "startSlide(svg:height: 10.6667in)\ndrawGraphicObject(librevenge:mime-type: \
application/pdf, svg:height: 0.5806in, svg:width: 3.6282in, svg:x: 4.8641in, svg:y: 4.6205in)\nendSlide()\n";
        assert_eq!(parse(trace).expect("a trace")[0][0].0, "application/pdf");
    }
}
