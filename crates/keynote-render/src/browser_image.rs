//! Pictures a browser cannot show: TIFF (Keynote stores pasted screenshots as TIFF) is
//! re-encoded as PNG, a PDF's first page is rasterised to PNG (`browser_pdf`, ADR 0028;
//! native builds only, not the wasm player).
//! Everything else, and any TIFF or PDF we cannot decode, passes through as is. The colour
//! profile is not carried over.

use std::io::{Cursor, Write};

use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::ColorType;

/// The first bytes of every PNG file.
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The largest picture converted, in pixels; bigger ones pass through unchanged.
const MAX_PIXELS: u64 = 120_000_000;

/// The bytes to hand to a browser for package entry `entry`: a TIFF or PDF becomes a PNG.
#[must_use]
pub fn browser_bytes(entry: &str, bytes: Vec<u8>) -> Vec<u8> {
    let extension = entry.rsplit('.').next().unwrap_or_default();
    let is_tiff = extension.eq_ignore_ascii_case("tif") || extension.eq_ignore_ascii_case("tiff");
    let converted = if is_tiff {
        tiff_to_png(&bytes)
    } else if extension.eq_ignore_ascii_case("pdf") {
        pdf_to_png(&bytes)
    } else {
        None
    };
    converted.unwrap_or(bytes)
}

/// The MIME type of `bytes` stored as `entry`: PNG when the bytes are a PNG (a converted
/// TIFF or PDF), else by the entry's extension.
#[must_use]
pub fn browser_mime(entry: &str, bytes: &[u8]) -> &'static str {
    if bytes.starts_with(PNG_SIGNATURE) {
        "image/png"
    } else {
        keynote::mime_type(entry)
    }
}

/// A PDF's first page as PNG (native builds). The web player's wasm module leaves PDFs as
/// stored: the rasteriser would quadruple its size (ADR 0028).
#[cfg(not(target_arch = "wasm32"))]
fn pdf_to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    crate::browser_pdf::pdf_to_png(bytes)
}

#[cfg(target_arch = "wasm32")]
fn pdf_to_png(_bytes: &[u8]) -> Option<Vec<u8>> {
    None
}

/// Decodes a TIFF and encodes it as an 8-bit PNG; `None` for layouts we do not handle.
fn tiff_to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut decoder = Decoder::new(Cursor::new(bytes))
        .ok()?
        .with_limits(Limits::default());
    let (width, height) = decoder.dimensions().ok()?;
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }
    let color = decoder.colortype().ok()?;
    let samples: Vec<u8> = match decoder.read_image().ok()? {
        DecodingResult::U8(data) => data,
        DecodingResult::U16(data) => data.iter().map(|v| v.to_be_bytes()[0]).collect(),
        _ => return None,
    };
    // PNG colour types: 0 grey, 2 RGB, 4 grey + alpha, 6 RGB + alpha.
    let (kind, channels, pixels) = match color {
        ColorType::Gray(8 | 16) => (0, 1, samples),
        ColorType::GrayA(8 | 16) => (4, 2, samples),
        ColorType::RGB(8 | 16) => (2, 3, samples),
        ColorType::RGBA(8 | 16) => (6, 4, samples),
        ColorType::CMYK(8 | 16) => (2, 3, cmyk_to_rgb(&samples)),
        _ => return None,
    };
    let row = usize::try_from(width).ok()?.checked_mul(channels)?;
    if pixels.len() != row.checked_mul(usize::try_from(height).ok()?)? {
        return None;
    }
    Some(png(width, height, kind, row, &pixels))
}

fn cmyk_to_rgb(samples: &[u8]) -> Vec<u8> {
    let mix = |ink: u8, black: u8| {
        let value = u16::from(255 - ink) * u16::from(255 - black) / 255;
        u8::try_from(value).unwrap_or(u8::MAX)
    };
    let (pixels, _) = samples.as_chunks::<4>();
    pixels
        .iter()
        .flat_map(|p| [mix(p[0], p[3]), mix(p[1], p[3]), mix(p[2], p[3])])
        .collect()
}

/// A PNG file of 8-bit samples: signature, IHDR, one IDAT (rows without filtering), IEND.
fn png(width: u32, height: u32, kind: u8, row: usize, pixels: &[u8]) -> Vec<u8> {
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, kind, 0, 0, 0]);
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    for line in pixels.chunks_exact(row) {
        // Writing into a Vec cannot fail.
        let _ = zlib.write_all(&[0]);
        let _ = zlib.write_all(line);
    }
    let data = zlib.finish().unwrap_or_default();
    let mut out = PNG_SIGNATURE.to_vec();
    for (name, body) in [
        (b"IHDR", header.as_slice()),
        (b"IDAT", data.as_slice()),
        (b"IEND", &[]),
    ] {
        out.extend_from_slice(&u32::try_from(body.len()).unwrap_or(u32::MAX).to_be_bytes());
        let mut crc = flate2::Crc::new();
        crc.update(name);
        crc.update(body);
        out.extend_from_slice(name);
        out.extend_from_slice(body);
        out.extend_from_slice(&crc.sum().to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use tiff::encoder::{colortype, TiffEncoder};

    fn tiff_rgb(width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        let mut file = Cursor::new(Vec::new());
        let mut encoder = TiffEncoder::new(&mut file).unwrap();
        encoder
            .write_image::<colortype::RGB8>(width, height, pixels)
            .unwrap();
        file.into_inner()
    }

    #[test]
    fn a_tiff_becomes_a_png_with_the_same_pixels() {
        let pixels = [255, 0, 0, 0, 255, 0, 0, 0, 255, 10, 20, 30];
        let out = browser_bytes("Data/pasted-image-1.TIFF", tiff_rgb(2, 2, &pixels));
        assert!(out.starts_with(PNG_SIGNATURE));
        assert_eq!(browser_mime("Data/pasted-image-1.tiff", &out), "image/png");
        // IHDR: 2 x 2, 8 bit, RGB.
        assert_eq!(&out[16..26], &[0, 0, 0, 2, 0, 0, 0, 2, 8, 2]);
        let length = usize::try_from(u32::from_be_bytes(out[33..37].try_into().unwrap())).unwrap();
        assert_eq!(&out[37..41], b"IDAT");
        let mut rows = Vec::new();
        let mut inflate = flate2::read::ZlibDecoder::new(&out[41..41 + length]);
        inflate.read_to_end(&mut rows).unwrap();
        assert_eq!(rows, [&[0][..], &pixels[..6], &[0], &pixels[6..]].concat());
    }

    #[test]
    fn other_pictures_and_broken_tiffs_pass_through() {
        assert_eq!(browser_bytes("Data/a.jpg", vec![1, 2, 3]), [1, 2, 3]);
        assert_eq!(browser_bytes("Data/a.tiff", vec![1, 2, 3]), [1, 2, 3]);
        assert_eq!(browser_mime("Data/a.tiff", &[1, 2, 3]), "image/tiff");
    }
}
