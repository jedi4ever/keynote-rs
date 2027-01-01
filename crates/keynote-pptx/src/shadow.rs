//! Shadows and reflections.

use pptx_writer::{Reflection, Shadow};

use crate::context::Context;
use crate::units::{color, emu};
use crate::Loss;

/// The renderer's reflection reach: 0.37 of the object's height, at most 110 points
/// (`keynote-render` `html_reflection`, inferred from few samples).
const FADE_SHARE: f64 = 0.37;
const FADE_MAX: f64 = 110.0;

/// A Keynote shadow as an outer shadow. Contact and curved shadows have no DrawingML
/// equivalent: they are written as drop shadows with the same offset and blur, and counted.
pub(crate) fn shadow(s: &keynote::Shadow, cx: &mut Context) -> Shadow {
    if s.kind != keynote::ShadowKind::Drop {
        cx.left_out.add(Loss::ShadowKind, 1);
    }
    let (dx, dy) = (finite(s.dx), finite(s.dy));
    // y grows downwards on both sides, so atan2 is already clockwise from the right.
    let direction = if dx == 0.0 && dy == 0.0 {
        0.0
    } else {
        dy.atan2(dx).to_degrees()
    };
    Shadow::new(
        color(&s.color),
        emu(finite(s.blur).max(0.0)),
        emu(dx.hypot(dy)),
        direction,
    )
}

/// A reflection below an object `height` points tall.
pub(crate) fn reflection(r: keynote::Reflection, height: f64) -> Reflection {
    let reach = if height > 0.0 {
        (FADE_SHARE * height).min(FADE_MAX) / height
    } else {
        FADE_SHARE
    };
    Reflection::new(finite(r.opacity).clamp(0.0, 1.0), reach)
}

fn finite(v: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::testing::with_context;

    fn black() -> keynote::Color {
        keynote::Color {
            alpha: 0.5,
            ..keynote::Color::default()
        }
    }

    #[test]
    fn a_drop_shadow_keeps_offset_blur_and_colour_and_other_kinds_are_counted() {
        let drop = keynote::Shadow {
            color: black(),
            dx: 3.0,
            dy: 4.0,
            blur: 6.0,
            kind: keynote::ShadowKind::Drop,
        };
        let (s, left) = with_context(|cx| {
            let s = shadow(&drop, cx);
            shadow(
                &keynote::Shadow {
                    kind: keynote::ShadowKind::Contact,
                    ..drop.clone()
                },
                cx,
            );
            (s, cx.left_out.clone())
        });
        assert_eq!((s.distance.get(), s.blur.get()), (5 * 12_700, 6 * 12_700));
        assert_eq!(format!("{:.2}", s.direction), "53.13");
        assert!((s.color.alpha - 0.5).abs() < 1e-9);
        assert_eq!(left.count(Loss::ShadowKind), 1);
    }

    #[test]
    fn a_reflection_fades_within_the_renderers_reach() {
        let r = keynote::Reflection { opacity: 0.4 };
        assert_eq!(format!("{:.2}", reflection(r, 100.0).reach), "0.37");
        assert_eq!(format!("{:.3}", reflection(r, 1000.0).reach), "0.110");
    }
}
