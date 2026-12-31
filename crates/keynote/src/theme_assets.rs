//! Stand-in colours for pictures of Keynote's own themes. A Keynote 6+ deck names such a
//! picture (package metadata field 4 entry, field 5: `theme/picture_name`) without storing
//! it: the picture ships with the application. The colours here are what Keynote's own
//! slide thumbnails show at the slide's border where the picture is the background
//! (`tools/thumbs/asset_colours.py`, counts in `docs/format/keynote-iwa.md`); no picture
//! of Apple's is stored or shipped.

/// (picture name without its theme folder, lower case; sRGB colour).
const COLOURS: [(&str, u32); 18] = [
    ("blackboard_10x7", 0x3f_41_4e),
    ("blueprint_blue_hd", 0x3a_39_46),
    ("chipboard_hd", 0xb3_a7_99),
    ("cotton_paper_10x7", 0xf9_f6_ef),
    ("cotton_paper_hd", 0xf7_f6_f0),
    ("editorial_10x7", 0xed_ea_e3),
    ("gradient_10x7", 0x25_24_43),
    ("gradient_hd", 0x26_26_44),
    ("graphpaper_plain", 0xe6_e7_e9),
    ("industrial_10x7", 0x16_10_17),
    ("leatherbook_cover_hd", 0x34_25_1e),
    ("leatherbook_plain_hd", 0xd7_cf_c2),
    ("showroom2_1024x768", 0xe1_e3_e8),
    ("showroom2_hd", 0xdc_df_e4),
    ("spotlight_10x7", 0x45_45_45),
    ("spotlight_hd", 0x45_45_45),
    ("vintage_cover", 0x84_88_6a),
    ("vintage_plain", 0xe3_db_b4),
];

/// The colour Keynote shows for the theme picture `asset` (`theme/name`), when measured.
pub(crate) fn stand_in(asset: &str) -> Option<crate::Color> {
    let name = asset.rsplit('/').next()?.to_ascii_lowercase();
    let (_, rgb) = COLOURS.iter().find(|(known, _)| *known == name)?;
    let channel = |shift: u32| f64::from((rgb >> shift) & 0xff) / 255.0;
    Some(crate::Color::new(channel(16), channel(8), channel(0), 1.0))
}
