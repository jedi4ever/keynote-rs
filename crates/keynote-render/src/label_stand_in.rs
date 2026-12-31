//! Drawn stand-ins for picture bullets of Keynote's own themes (ADR 0047). A deck names such
//! a picture (`bullets/bullet_gbutton_gray`) without holding it: the picture ships with the
//! application, and Apple's pictures are not ours to ship. Each known name is drawn as a
//! plain shape in the colour and size Keynote's own thumbnails show for it (measured on
//! pair images of the downloaded decks, counts in `docs/format/keynote-iwa.md`); unknown
//! names keep the plain dot.

/// Shapes a stand-in can take.
#[derive(Clone, Copy)]
enum Shape {
    /// A filled circle.
    Disc,
    /// A five-pointed star.
    Star,
}

/// (picture name without its theme folder, lower case; shape; sRGB colour; size in ems
/// of the label, i.e. the text size times the label scale).
/// Measured as the ink box of the bullet in Keynote's thumbnails: grey button 27 pt for a
/// 22.5 pt label, blue button 13.5 pt for 10 pt, silver star 9.6 pt for 16.5 pt and 5.8 pt
/// for 10 pt (the star's points fill about 0.7 of its box, hence 0.8).
const STAND_INS: [(&str, Shape, u32, f64); 3] = [
    ("bullet_gbutton_gray", Shape::Disc, 0xda_dd_e4, 1.2),
    ("bullet_gbutton-blue", Shape::Disc, 0xb4_c0_da, 1.1),
    ("bullet_star-silver", Shape::Star, 0xde_de_de, 0.8),
];

/// Where a mark's centre sits above the baseline, in ems of the text: about half the
/// x-height, where Keynote centres its bullets.
pub(crate) const MIDDLE: f64 = 0.26;

/// An inline SVG standing in for the theme picture `asset` (`theme/name`); `em` is the
/// label's size and `text_em` the text's, in points. `None` for a picture not measured.
pub(crate) fn svg(asset: &str, em: f64, text_em: f64) -> Option<String> {
    let name = asset.rsplit('/').next()?.to_ascii_lowercase();
    let (_, shape, rgb, ems) = STAND_INS.iter().find(|(known, ..)| *known == name)?;
    let side = em * ems;
    let raise = MIDDLE * text_em - side / 2.0;
    let fill = format!("#{rgb:06x}");
    let body = match shape {
        Shape::Disc => format!("<circle cx=\"5\" cy=\"5\" r=\"5\" fill=\"{fill}\"/>"),
        Shape::Star => format!(
            "<polygon points=\"5,0 6.18,3.38 9.76,3.45 6.9,5.62 7.94,9.05 5,7 2.06,9.05 3.1,5.62 \
             0.24,3.45 3.82,3.38\" fill=\"{fill}\"/>"
        ),
    };
    Some(format!(
        "<svg viewBox=\"0 0 10 10\" style=\"width:calc(var(--k,1)*{side:.1}px);\
         height:calc(var(--k,1)*{side:.1}px);vertical-align:calc(var(--k,1)*{raise:.1}px)\">{body}</svg>"
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn known_names_draw_a_shape_whatever_their_theme_folder_or_case() {
        let svg = super::svg("Bullets/Bullet_GButton_Gray", 10.0, 20.0).unwrap();
        assert!(
            svg.contains("<circle") && svg.contains("width:calc(var(--k,1)*12.0px)"),
            "{svg}"
        );
        // Centred half an x-height up: 0.26 x 20 - 12 / 2.
        assert!(svg.contains("vertical-align:calc(var(--k,1)*-0.8px)"), "{svg}");
        assert!(super::svg("black/bullet_star-silver", 10.0, 20.0)
            .unwrap()
            .contains("<polygon"));
        // Seen but not measurable (dark on dark): stays a dot.
        assert_eq!(super::svg("Bullets/bullet_blackmetal", 10.0, 20.0), None);
    }

    #[test]
    fn unknown_names_have_no_stand_in() {
        assert_eq!(super::svg("Some Theme/bullet_unknown", 10.0, 20.0), None);
    }
}
