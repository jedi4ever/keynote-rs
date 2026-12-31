//! PDF pictures (vector art, pasted diagrams) for browsers, which cannot show a PDF in
//! `<img>`: the first page is rasterised with `hayro` (pure Rust, ADR 0028) into a PNG
//! that keeps its transparency. A PDF that does not parse or render, or whose page has no
//! usable size, passes through unchanged. Only the part inside the page's art box is kept
//! (`browser_pdf_art`).

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::TRANSPARENT;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};

/// Pixels per PDF point: twice the page's size, sharp on high-density screens.
const SCALE: f32 = 2.0;
/// The longest side of a rasterised page, in pixels; bigger pages are scaled down to it.
const MAX_SIDE: f32 = 4096.0;
/// The largest page accepted, in points per side (PDF's own limit is 14 400).
const MAX_POINTS: f32 = 14_400.0;

/// The first page of the PDF `bytes` as a PNG with alpha; `None` when it cannot be drawn.
#[must_use]
pub(crate) fn pdf_to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    if !bytes.starts_with(b"%PDF") {
        return None;
    }
    let bytes = bytes.to_vec();
    // The rasteriser reads untrusted data: a panic inside it must not take the caller down.
    std::panic::catch_unwind(move || rasterise(bytes)).ok().flatten()
}

fn rasterise(bytes: Vec<u8>) -> Option<Vec<u8>> {
    let pdf = Pdf::new(bytes).ok()?;
    let page = pdf.pages().first()?;
    let (width, height) = page.render_dimensions();
    let boxes = crate::browser_pdf_art::boxes(page);
    let scale = page_scale(width, height)?;
    let settings = PixmapSettings {
        x_scale: scale,
        y_scale: scale,
        bg_color: TRANSPARENT,
    };
    let cache = RenderCache::new();
    let interpreter = InterpreterSettings::default();
    let pixmap = render(page, &cache, &interpreter, &RenderSettings::default(), &settings);
    let part =
        boxes.and_then(|(crop, art)| crate::browser_pdf_art::part_in_pixels(crop, art, f64::from(scale)));
    let pixmap = match part {
        Some(part) => crate::browser_pdf_art::cut(&pixmap, part)?,
        None => pixmap,
    };
    if pixmap.width() == 0 || pixmap.height() == 0 {
        return None;
    }
    pixmap.into_png().ok()
}

/// Pixels per point for a page of `width` x `height` points: [`SCALE`], less when the
/// longest side would pass [`MAX_SIDE`]; `None` for an empty, broken or oversized page.
fn page_scale(width: f32, height: f32) -> Option<f32> {
    let longest = width.max(height);
    // NaN and infinity fall outside the range too.
    let usable = |side: f32| (0.5..=MAX_POINTS).contains(&side);
    if !usable(width) || !usable(height) {
        return None;
    }
    Some(SCALE.min(MAX_SIDE / longest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_is_twice_the_page_but_the_longest_side_stays_capped() {
        assert_eq!(format!("{:?}", page_scale(100.0, 50.0)), "Some(2.0)");
        assert_eq!(format!("{:?}", page_scale(8192.0, 10.0)), "Some(0.5)");
        assert_eq!(page_scale(0.0, 10.0), None);
        assert_eq!(page_scale(f32::NAN, 10.0), None);
        assert_eq!(page_scale(20_000.0, 10.0), None);
    }
}
