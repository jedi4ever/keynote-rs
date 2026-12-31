//! Shadows: drop and curved shadows as a CSS `drop-shadow` filter on the object, contact
//! shadows as a blurred flat ellipse on the "floor" under the object.

use std::fmt::Write as _;

use keynote::{Frame, Shadow, ShadowKind};

use crate::css_color::declarations;

/// `;filter:drop-shadow(...)` for an object with a drop or curved shadow, else nothing.
pub(crate) fn shadow_css(shadow: Option<&Shadow>) -> String {
    match shadow.filter(|s| s.color.alpha > 0.0 && s.kind != ShadowKind::Contact) {
        Some(s) => {
            let shadow = |paint: &dyn Fn(&keynote::Color) -> String| {
                format!(
                    "drop-shadow({:.1}px {:.1}px {:.1}px {})",
                    s.dx,
                    s.dy,
                    s.blur,
                    paint(&s.color)
                )
            };
            let css = declarations("filter", &[&s.color], &shadow);
            format!(";{}", css.trim_end_matches(';'))
        }
        None => String::new(),
    }
}

/// A contact shadow under `frame`: a flat ellipse below the bottom edge, its distance growing
/// with the shadow's offset.
pub(crate) fn contact_html(frame: &Frame, shadow: Option<&Shadow>, out: &mut String) {
    let Some(s) = shadow.filter(|s| s.kind == ShadowKind::Contact && s.color.alpha > 0.0) else {
        return;
    };
    let offset = s.dx.hypot(s.dy);
    let height = (frame.height * 0.08).clamp(4.0, 24.0);
    let top = frame.y + frame.height + offset / 3.0 - height / 2.0;
    let _ = write!(
        out,
        "<div class=\"contact\" style=\"position:absolute;left:{:.1}px;top:{top:.1}px;width:{:.1}px;\
height:{height:.1}px;border-radius:50%;{}filter:blur({:.1}px)\"></div>",
        frame.x,
        frame.width,
        declarations("background", &[&s.color], &|paint| paint(&s.color)),
        (s.blur / 4.0).max(1.0)
    );
}
