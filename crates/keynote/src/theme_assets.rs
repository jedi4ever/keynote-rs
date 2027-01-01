//! Stand-ins for pictures of Keynote's own themes. A Keynote 6+ deck names such a picture
//! (package metadata field 4 entry, field 5: `theme/picture_name`) without storing it: the
//! picture ships with the application. The colours here are what Keynote's own slide
//! thumbnails show where the picture is the slide's background: one colour where it is
//! even, else the colours down the slide's left edge and top and bottom (measured with
//! `tools/thumbs/asset_colours.py`; counts in `docs/format/keynote-iwa.md`). No picture
//! of Apple's is stored or shipped.

use crate::{Color, Fill, GradientKind};

/// (picture name without its theme folder, lower case; sRGB colours from top to bottom,
/// evenly spaced).
const PICTURES: [(&str, &[u32]); 21] = [
    ("blackboard_10x7", &[0x4e_51_5c, 0x39_3c_49, 0x2c_2e_3b]),
    ("blackboard_bk", &[0x6d_6e_78]),
    ("blueprint_blue_hd", &[0x3a_39_46]),
    ("chipboard_hd", &[0xb3_a7_99]),
    ("cotton_paper_10x7", &[0xf9_f6_ef]),
    ("cotton_paper_hd", &[0xf7_f6_f0]),
    ("editorial_10x7", &[0xed_ea_e3]),
    (
        "gradient_10x7",
        &[0x03_03_05, 0x05_03_10, 0x25_24_43, 0x58_56_6e, 0x72_70_85],
    ),
    (
        "gradient_hd",
        &[0x03_03_05, 0x05_03_10, 0x26_26_44, 0x58_56_6e, 0x73_72_83],
    ),
    ("graphpaper_plain", &[0xe6_e7_e9]),
    ("industrial_10x7", &[0x16_10_17]),
    ("leatherbook_cover_hd", &[0x34_25_1e]),
    ("leatherbook_plain_hd", &[0xf4_ed_dd]),
    ("showroom2_1024x768", &[0xdf_e2_e7, 0xef_f0_f4]),
    ("showroom2_hd", &[0xdc_df_e4]),
    ("showroom_1024x768", &[0xdf_e2_e7, 0xef_f0_f4]),
    (
        "spotlight_10x7",
        &[0x68_68_68, 0x51_51_51, 0x44_44_44, 0x37_37_37, 0x31_31_31],
    ),
    (
        "spotlight_hd",
        &[0x68_68_68, 0x51_51_51, 0x44_44_44, 0x37_37_37, 0x31_31_31],
    ),
    (
        "storyboard_plain",
        &[0x1a_22_25, 0x1a_20_22, 0x13_17_19, 0x0e_11_12, 0x0c_10_11],
    ),
    ("vintage_cover", &[0x84_88_6a]),
    ("vintage_plain", &[0xe3_db_b4]),
];

fn colour(rgb: u32) -> Color {
    let channel = |shift: u32| f64::from((rgb >> shift) & 0xff) / 255.0;
    Color::new(channel(16), channel(8), channel(0), 1.0)
}

/// What Keynote shows for the theme picture `asset` (`theme/name`), when measured: a
/// colour, or a gradient whose first stop is at the top.
pub(crate) fn stand_in(asset: &str) -> Option<Fill> {
    let name = asset.rsplit('/').next()?.to_ascii_lowercase();
    // Keynote 2-5 name the file: `Storyboard_plain.tiff`, a copy `Showroom2_1024x768-1.jpg`.
    let name = name.split('.').next().unwrap_or_default();
    let name = match name.rsplit_once('-') {
        Some((stem, copy)) if !copy.is_empty() && copy.bytes().all(|b| b.is_ascii_digit()) => stem,
        _ => name,
    };
    let (_, colours) = PICTURES.iter().find(|(known, _)| *known == name)?;
    if let [only] = colours {
        return Some(Fill::Color(colour(*only)));
    }
    let last = f64::from(u32::try_from(colours.len() - 1).ok()?);
    let stops = (0u32..)
        .zip(colours.iter())
        .map(|(i, rgb)| (f64::from(i) / last, colour(*rgb)));
    Some(Fill::Gradient {
        kind: GradientKind::Linear,
        stops: stops.collect(),
        // Counter-clockwise from the x axis: the line runs from the top down.
        angle: -std::f64::consts::FRAC_PI_2,
    })
}
