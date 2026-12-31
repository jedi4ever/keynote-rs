//! Reflections: a mirror image of the object below its bottom edge, fading out downwards,
//! drawn with `-webkit-box-reflect` (Chrome, Safari, Edge; Firefox draws none). ADR 0041.

use keynote::Reflection;

/// How far down the reflection reaches before it has faded out, as a share of the object's
/// height. Measured on Keynote's own thumbnail of `shape-style.key` slide 9 (dirs 6-9): two
/// 100 pt squares (opacity 0.5 and 0.86) whose reflections start at the stored opacity and
/// fade linearly to nothing about 37 pt below them. Whether the length grows with the
/// object is not known (one size in the corpus): inferred, coverage-deck slide 54.
pub(crate) const FADE_SHARE: f64 = 0.37;

/// The longest fade, in points. Keynote's thumbnails of ten larger reflected pictures (own
/// and downloaded decks, counts only: heights 100 to 750 pt) show the reflection gone 70 to
/// 170 pt below the picture whatever its height, so the share above holds for small objects
/// only. A cap fitted to few samples: inferred, coverage-deck slide 54.
pub(crate) const FADE_MAX: f64 = 110.0;

/// `;-webkit-box-reflect:...` for an element `box_height` px tall whose object (`object_height`
/// px) ends `gap` px above the element's bottom edge, else nothing.
pub(crate) fn reflection_css(
    reflection: Option<&Reflection>,
    gap: f64,
    box_height: f64,
    object_height: f64,
) -> String {
    let Some(r) = reflection.filter(|r| r.opacity > 0.0 && box_height > 0.0) else {
        return String::new();
    };
    // The mask is laid over the unmirrored box: `opacity` at the object's bottom edge,
    // clear `FADE_SHARE` of its height (at most `FADE_MAX`) above it (after mirroring: below).
    let share = |px: f64| (100.0 * px / box_height).clamp(0.0, 100.0);
    let full = share(box_height - gap);
    let clear = share(box_height - gap - (FADE_SHARE * object_height).min(FADE_MAX));
    format!(
        ";-webkit-box-reflect:below {:.2}px linear-gradient(transparent {clear:.1}%, \
rgba(0,0,0,{:.3}) {full:.1}%)",
        0.0 - 2.0 * gap,
        r.opacity
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_reflection_no_css() {
        assert_eq!(reflection_css(None, 0.0, 10.0, 10.0), "");
    }

    #[test]
    fn the_mirror_line_moves_up_by_the_gap_and_the_fade_starts_at_the_object() {
        let css = reflection_css(Some(&Reflection { opacity: 0.5 }), 4.0, 108.0, 100.0);
        assert!(css.starts_with(";-webkit-box-reflect:below -8.00px "), "{css}");
        // Object bottom at 104 of 108 px (96.3 %); clear 37 px above it (62.0 %).
        assert!(
            css.ends_with("(transparent 62.0%, rgba(0,0,0,0.500) 96.3%)"),
            "{css}"
        );
    }

    /// Keynote's thumbnails of large pictures (own and downloaded decks, 10 pictures of 100
    /// to 750 pt): the reflection is gone 70 to 170 pt below the picture, never 0.37 of a
    /// 700 pt height.
    #[test]
    fn a_tall_object_fades_within_the_longest_measured_reach() {
        let css = reflection_css(Some(&Reflection { opacity: 0.5 }), 0.0, 715.0, 715.0);
        assert!(
            css.ends_with("(transparent 84.6%, rgba(0,0,0,0.500) 100.0%)"),
            "{css}"
        );
    }
}
