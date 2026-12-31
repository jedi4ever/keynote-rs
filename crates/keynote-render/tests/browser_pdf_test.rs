//! PDF pictures reach browsers as PNG of their first page (ADR 0028). The PDFs are built
//! by hand (`one_page_pdf`): one page, a filled rectangle, no background.

use iwork_testkit::one_page_pdf as pdf;
use keynote_render::{browser_bytes, browser_mime};

/// Width, height and RGBA pixels of a PNG.
fn decode(png_bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::ALPHA | png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut pixels).unwrap();
    assert_eq!(frame.color_type, png::ColorType::Rgba);
    pixels.truncate(frame.buffer_size());
    (frame.width, frame.height, pixels)
}

fn pixel(pixels: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let at = usize::try_from((y * width + x) * 4).unwrap();
    pixels[at..at + 4].try_into().unwrap()
}

#[test]
fn a_pdf_becomes_a_png_of_its_page_at_twice_its_size() {
    // A red rectangle from (10, 10) to (40, 30) points, PDF's y axis pointing up.
    let out = browser_bytes("Data/art.pdf", pdf(100, 50, "1 0 0 rg 10 10 30 20 re f"));
    assert_eq!(browser_mime("Data/art.pdf", &out), "image/png");
    let (width, height, pixels) = decode(&out);
    assert_eq!((width, height), (200, 100));
    // Inside the rectangle: x 20..80, y 40..80 in pixels (y down).
    assert_eq!(pixel(&pixels, width, 50, 60), [255, 0, 0, 255]);
    // Outside it the page has no background: fully transparent.
    assert_eq!(pixel(&pixels, width, 2, 2)[3], 0);
    assert_eq!(pixel(&pixels, width, 150, 60)[3], 0);
}

#[test]
fn a_huge_page_is_scaled_down_to_the_longest_side_cap() {
    let out = browser_bytes(
        "Data/poster.pdf",
        pdf(14_000, 7_000, "0 0 1 rg 0 0 14000 7000 re f"),
    );
    let (width, height, pixels) = decode(&out);
    assert_eq!((width, height), (4096, 2048));
    assert_eq!(pixel(&pixels, width, 2000, 1000), [0, 0, 255, 255]);
}

#[test]
fn broken_pdfs_pass_through_unchanged() {
    let garbage = b"%PDF-1.4\n\x00\xff garbage trailer startxref 99999 %%EOF".to_vec();
    assert!(browser_bytes("Data/broken.pdf", garbage.clone()) == garbage);
    assert_eq!(browser_mime("Data/broken.pdf", &garbage), "application/pdf");
    let not_pdf = b"plain text".to_vec();
    assert!(browser_bytes("Data/text.pdf", not_pdf.clone()) == not_pdf);
}
