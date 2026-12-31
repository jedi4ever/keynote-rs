//! Loading helpers of [`crate::Presentation`]: the APXL XML (gzip-aware, capped) and movie
//! times in seconds.

use std::io::Read;

use iwork_core::package::Package;
use iwork_core::{IworkError, Limits};

use crate::deck_parts::DeckParts;
use crate::KeynoteError;

pub(crate) fn read_xml(package: &mut Package, name: &str, limits: &Limits) -> Result<Vec<u8>, KeynoteError> {
    let bytes = package.read(name)?;
    if !bytes.starts_with(&[0x1f, 0x8b]) {
        return Ok(bytes);
    }
    let mut xml = Vec::new();
    flate2::read::GzDecoder::new(bytes.as_slice())
        .take(limits.max_entry_bytes.saturating_add(1))
        .read_to_end(&mut xml)
        .map_err(|e| KeynoteError::BadGzip(e.to_string()))?;
    if xml.len() as u64 > limits.max_entry_bytes {
        return Err(IworkError::LimitExceeded {
            what: "decompressed XML size",
            limit: limits.max_entry_bytes,
            actual: xml.len() as u64,
        }
        .into());
    }
    Ok(xml)
}

/// Keynote 2-5 movie start and end times are in the movie's own units: divide by the time
/// scale in the movie's header (one read per movie that has them).
pub(crate) fn movie_seconds(parts: &mut DeckParts, package: &mut Package) {
    let movies = parts.slides.iter_mut().flat_map(|s| s.media.iter_mut());
    for media in movies {
        let (Some(entry), Some(playback)) = (media.entry.as_deref(), media.playback.as_mut()) else {
            continue;
        };
        let Some((start, end)) = playback.movie_units.take() else {
            continue;
        };
        let Some(scale) = package
            .read(entry)
            .ok()
            .and_then(|b| crate::media::movie_time_scale(&b))
        else {
            continue;
        };
        #[allow(clippy::cast_precision_loss)] // movie times are far below 2^52
        let seconds = |units: u64| units as f64 / f64::from(scale);
        playback.start = start.filter(|s| *s > 0).map(seconds);
        playback.end = end.map(seconds);
    }
}
