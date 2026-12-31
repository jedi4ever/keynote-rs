//! Keynote 1 test decks: a `presentation.apxl` with a theme, masters and slides.

// Each test file uses a subset of the builders.
#![allow(dead_code)]

use iwork_testkit::zip_package;
use keynote::{open_bytes, Color, Presentation};

/// A deck of `theme` (theme children: prototypes), `masters` (`master-slide` elements) and
/// `slides` (`slide` elements), with `extra` package entries.
pub fn open(theme: &str, masters: &str, slides: &str, extra: &[(&str, &[u8])]) -> Presentation {
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE APXL>
<presentation version="36"><theme slide-size="800 600">{theme}<master-slides>{masters}</master-slides></theme>
<slide-list>{slides}</slide-list></presentation>"#
    );
    let mut entries = vec![("presentation.apxl", xml.as_bytes())];
    entries.extend_from_slice(extra);
    open_bytes(zip_package(&entries, false)).unwrap()
}

/// One master `m` named `Bullets` holding `body` (drawables, prototypes, background).
pub fn master(body: &str) -> String {
    format!(r#"<master-slide id="m" name="Bullets">{body}</master-slide>"#)
}

/// A slide on master `m` holding `body`.
pub fn slide(body: &str) -> String {
    format!(r#"<slide master-slide-id="m">{body}</slide>"#)
}

/// The master title and body placeholders, visible, with frames.
pub const PLACEHOLDERS: &str = r#"<drawables>
  <title size="644 150" visibility="visible" vertical-alignment="middle" location="78 16"/>
  <body size="644 352" bullet-indentation="0 20 48 75 102 130" visibility="visible" vertical-alignment="top" location="78 170"/>
  <page-number size="39 23" visibility="hidden" location="380 570"/></drawables>"#;

pub fn grey(w: f64) -> Color {
    Color {
        red: w,
        green: w,
        blue: w,
        alpha: 1.0,
        space: keynote::ColorSpace::Srgb,
    }
}

pub fn rgb(red: f64, green: f64, blue: f64) -> Color {
    Color {
        red,
        green,
        blue,
        alpha: 1.0,
        space: keynote::ColorSpace::Srgb,
    }
}
