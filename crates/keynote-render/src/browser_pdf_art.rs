//! The part of a PDF page Keynote shows: the page (crop box) cut to its art box. A page
//! from a drawing program is often a whole sheet of paper with the drawing marked by the
//! art box; Keynote sizes and shows only that part (downloaded decks, numbers only: of 17
//! placed PDFs whose art box differs from the crop box, 14 are placed with the shape of
//! crop box cut to the art box, and 289 PDFs with only a smaller crop box with the crop
//! box's; one picture placed in a 401 x 183 frame shows a diagram from a 612 x 792 page
//! whose art box is 216.8 x 98.8). Trim and bleed boxes are not used.

use hayro::hayro_syntax::object::Rect;
use hayro::hayro_syntax::page::{Page, Rotation};
use hayro::vello_cpu::Pixmap;

/// `[left, top, width, height]` in pixels of the page rendered at `scale`: the part of
/// `crop` (the page) inside `art`, when that is smaller than the page; PDF y runs upwards.
pub(crate) fn part_in_pixels(crop: [f64; 4], art: [f64; 4], scale: f64) -> Option<[u16; 4]> {
    let [cx0, cy0, cx1, cy1] = crop;
    let (x0, y0) = (cx0.max(art[0]), cy0.max(art[1]));
    let (x1, y1) = (cx1.min(art[2]), cy1.min(art[3]));
    let (width, height) = (x1 - x0, y1 - y0);
    let (page_width, page_height) = (cx1 - cx0, cy1 - cy0);
    // Not a real cut: an empty or inside-out art box, or (nearly) the whole page.
    if width < 1.0 || height < 1.0 || width * height > 0.99 * page_width * page_height {
        return None;
    }
    let pixels = |v: f64| {
        let v = (v * scale).round();
        (0.0..=f64::from(u16::MAX)).contains(&v).then(|| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // range checked
            let p = v as u16;
            p
        })
    };
    Some([
        pixels(x0 - cx0)?,
        pixels(cy1 - y1)?,
        pixels(width)?.max(1),
        pixels(height)?.max(1),
    ])
}

/// The page's crop box and art box as `[x0, y0, x1, y1]`, when it has an art box and is
/// not turned (a turned page keeps its whole crop box).
pub(crate) fn boxes(page: &Page<'_>) -> Option<([f64; 4], [f64; 4])> {
    if !matches!(page.rotation(), Rotation::None) {
        return None;
    }
    let art = page.raw().get::<Rect>(b"ArtBox".as_slice())?;
    let crop = page.intersected_crop_box();
    let corners = |r: Rect| [r.x0.min(r.x1), r.y0.min(r.y1), r.x0.max(r.x1), r.y0.max(r.y1)];
    Some((corners(crop), corners(art)))
}

/// The `[left, top, width, height]` part of `pixmap` (clamped to it).
pub(crate) fn cut(pixmap: &Pixmap, [left, top, width, height]: [u16; 4]) -> Option<Pixmap> {
    let width = width.min(pixmap.width().checked_sub(left)?);
    let height = height.min(pixmap.height().checked_sub(top)?);
    if width == 0 || height == 0 {
        return None;
    }
    let mut out = Pixmap::new(width, height);
    let (source, stride) = (pixmap.data(), usize::from(pixmap.width()));
    for (row, target) in out.data_mut().chunks_mut(usize::from(width)).enumerate() {
        let start = (usize::from(top) + row) * stride + usize::from(left);
        target.copy_from_slice(source.get(start..start + usize::from(width))?);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawing_on_a_sheet_shows_only_its_art_box() {
        let letter = [0.0, 0.0, 612.0, 792.0];
        let art = [71.6, 374.0, 288.4, 472.8];
        // 216.8 x 98.8 points, 374 - 472.8 from the bottom: 319.2 from the top.
        assert_eq!(part_in_pixels(letter, art, 2.0), Some([143, 638, 434, 198]));
    }

    #[test]
    fn an_art_box_as_large_as_the_page_or_empty_changes_nothing() {
        let page = [0.0, 0.0, 400.0, 300.0];
        assert_eq!(part_in_pixels(page, page, 2.0), None);
        assert_eq!(part_in_pixels(page, [-10.0, -10.0, 500.0, 500.0], 2.0), None);
        assert_eq!(part_in_pixels(page, [500.0, 500.0, 600.0, 600.0], 2.0), None);
    }

    #[test]
    fn cutting_keeps_the_pixels_of_the_part() {
        let mut pixmap = Pixmap::new(4, 3);
        let marked = hayro::vello_cpu::color::PremulRgba8 {
            r: 9,
            g: 8,
            b: 7,
            a: 255,
        };
        pixmap.set_pixel(2, 1, marked);
        let part = cut(&pixmap, [2, 1, 5, 5]).unwrap();
        assert_eq!((part.width(), part.height()), (2, 2));
        assert_eq!(part.sample(0, 0).r, 9);
    }
}
