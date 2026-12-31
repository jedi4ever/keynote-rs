//! Keynote 2-5 character effects (ADR 0038; facts: `docs/format/apxl.md`, "Character
//! effects"): `tracking` (fraction of the font size), `underline` / `strikethru` (0 none,
//! 1 single), `outline` (1 hollow), `superscript` (0 normal, 1 super, 2 sub),
//! `baselineShift` (points), `capitalization` (0 none, 1 all, 2 small, 3 title caps) and
//! `textBackground` (a colour), `ligatures` (0 none, 1 default, 2 all; ADR 0045), each the
//! nearest stored value of the style chain.

use crate::apxl_style_props::color;
use crate::apxl_styles::{lookup, number};
use crate::xml_tree::Element;
use crate::{Capitals, Ligatures, Script, TextEffects, TextLine};

/// A stored small integer.
fn code(value: &Element) -> Option<i64> {
    // Small integers stored as numbers; anything else is not a code.
    #[allow(clippy::cast_possible_truncation)]
    number(value)
        .filter(|v| v.fract().abs() < f64::EPSILON && v.abs() < 1e6)
        .map(|v| v as i64)
}

/// The character effects of `chain` (nearest first).
pub(crate) fn effects(chain: &[&Element]) -> TextEffects {
    TextEffects {
        tracking: lookup(chain, "tracking", number),
        underline: lookup(chain, "underline", |v| TextLine::from_code(code(v)?)),
        strikethrough: lookup(chain, "strikethru", |v| TextLine::from_code(code(v)?)),
        outline: lookup(chain, "outline", |v| code(v).map(|c| c != 0)),
        shadow: None,
        script: lookup(chain, "superscript", |v| Script::from_code(code(v)?)),
        baseline_shift: lookup(chain, "baselineShift", number),
        capitals: lookup(chain, "capitalization", |v| Capitals::from_code(code(v)?)),
        highlight: lookup(chain, "textBackground", color),
        language: None,
        ligatures: lookup(chain, "ligatures", |v| Ligatures::from_code(code(v)?)),
    }
}
