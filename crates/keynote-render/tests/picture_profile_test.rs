//! A TIFF's colour profile (tag 34675) reaches the browser: the PNG it becomes carries the
//! same ICC profile in an `iCCP` chunk, so a browser colour-manages it as Keynote does
//! (ADR 0035).

use std::io::Cursor;

use keynote_render::browser_bytes;
use tiff::encoder::{colortype, TiffEncoder};
use tiff::tags::Tag;

/// A made-up but well-formed-looking ICC header of `size` bytes with colour space `space`.
fn profile(space: [u8; 4], size: usize) -> Vec<u8> {
    let mut icc = vec![0_u8; size];
    icc[..4].copy_from_slice(&u32::try_from(size).unwrap().to_be_bytes());
    icc[12..16].copy_from_slice(b"mntr");
    icc[16..20].copy_from_slice(&space);
    icc[20..24].copy_from_slice(b"XYZ ");
    icc[36..40].copy_from_slice(b"acsp");
    for (i, byte) in icc.iter_mut().enumerate().skip(128) {
        *byte = u8::try_from(i % 251).unwrap();
    }
    icc
}

fn tiff_with(icc: Option<&[u8]>, cmyk: bool) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    let mut encoder = TiffEncoder::new(&mut file).unwrap();
    if cmyk {
        let mut image = encoder.new_image::<colortype::CMYK8>(2, 1).unwrap();
        if let Some(icc) = icc {
            image.encoder().write_tag(Tag::IccProfile, icc).unwrap();
        }
        image.write_data(&[0, 0, 0, 0, 255, 0, 0, 0]).unwrap();
    } else {
        let mut image = encoder.new_image::<colortype::RGB8>(2, 1).unwrap();
        if let Some(icc) = icc {
            image.encoder().write_tag(Tag::IccProfile, icc).unwrap();
        }
        image.write_data(&[255, 0, 0, 0, 255, 0]).unwrap();
    }
    file.into_inner()
}

fn png_profile(png: &[u8]) -> Option<Vec<u8>> {
    let reader = png::Decoder::new(Cursor::new(png)).read_info().unwrap();
    reader.info().icc_profile.as_ref().map(|p| p.to_vec())
}

#[test]
fn the_png_of_a_tiff_with_a_profile_carries_that_profile() {
    let icc = profile(*b"RGB ", 600);
    let png = browser_bytes("Data/shot.tiff", tiff_with(Some(&icc), false));
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(png_profile(&png), Some(icc));
    // The pixels are untouched.
    let mut reader = png::Decoder::new(Cursor::new(&png)).read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut pixels).unwrap();
    assert_eq!(pixels, [255, 0, 0, 0, 255, 0]);
}

#[test]
fn a_tiff_without_a_profile_or_with_one_for_other_pixels_gets_none() {
    let png = browser_bytes("Data/shot.tiff", tiff_with(None, false));
    assert_eq!(png_profile(&png), None);
    // A CMYK profile cannot describe the RGB pixels the CMYK picture becomes.
    let png = browser_bytes("Data/shot.tiff", tiff_with(Some(&profile(*b"CMYK", 600)), true));
    assert_eq!(png_profile(&png), None);
    // Nor a grey one, nor something too short to be a profile.
    let png = browser_bytes("Data/shot.tiff", tiff_with(Some(&profile(*b"GRAY", 600)), false));
    assert_eq!(png_profile(&png), None);
    let png = browser_bytes("Data/shot.tiff", tiff_with(Some(&[1, 2, 3]), false));
    assert_eq!(png_profile(&png), None);
}
