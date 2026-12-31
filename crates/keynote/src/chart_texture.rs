//! Colours of the texture pictures Keynote 3-5 put on 3D chart series. Keynote 5 names the
//! pictures inside the application without storing them, so their colours come from this
//! table: the mean colour of each picture as stored in Keynote 3 and 4 packages
//! (`theme-files/`; facts and source: `docs/format/charts.md`, inferred).

use crate::Color;

/// (picture name stem, mean red, green, blue in 0-255).
const MEANS: [(&str, [u8; 3]); 12] = [
    ("stone_marble_barA_flat", [44, 71, 74]),
    ("stone_marble_barA_grad", [40, 65, 69]),
    ("stone_marble_barB_flat", [179, 174, 155]),
    ("stone_marble_barB_grad", [174, 170, 150]),
    ("stone_marble_barC_flat", [125, 61, 53]),
    ("stone_marble_barC_grad", [123, 57, 49]),
    ("stone_marble_barD_flat", [92, 96, 102]),
    ("stone_marble_barD_grad", [88, 92, 98]),
    ("stone_marble_barE_flat", [170, 109, 74]),
    ("stone_marble_barE_grad", [169, 103, 68]),
    ("stone_marble_barF_flat", [141, 125, 116]),
    ("stone_marble_barF_grad", [137, 120, 111]),
];

/// The mean colour of the texture picture at `path` (Keynote 5 adds `_hi` to the name).
pub(crate) fn texture_color(path: &str) -> Option<Color> {
    let name = path.rsplit('/').next()?;
    let stem = name.split('-').next()?.trim_end_matches("_hi");
    MEANS
        .iter()
        .find(|(known, _)| *known == stem)
        .map(|(_, [r, g, b])| Color {
            red: f64::from(*r) / 255.0,
            green: f64::from(*g) / 255.0,
            blue: f64::from(*b) / 255.0,
            alpha: 1.0,
            space: crate::ColorSpace::Srgb,
        })
}
