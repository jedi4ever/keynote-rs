//! DrawingML paint: colours, fills, lines and effects.

use std::fmt::Write as _;

use crate::write::rels::PartContext;
use crate::write::xml::{angle, emu, pct};
use crate::{Color, Fill, GradientStop, Reflection, Shadow};

const MAX_POSITIVE: i64 = crate::units::MAX_COORDINATE;

/// `a:srgbClr`, with an `a:alpha` child when `color`'s opacity times `fade` is below 1.
pub(crate) fn color(color: Color, fade: f64) -> String {
    let alpha = pct(color.alpha * fade, 0, 100_000);
    if alpha >= 100_000 {
        format!("<a:srgbClr val=\"{}\"/>", color.hex())
    } else {
        format!(
            "<a:srgbClr val=\"{}\"><a:alpha val=\"{alpha}\"/></a:srgbClr>",
            color.hex()
        )
    }
}

fn stops(list: &[GradientStop], fade: f64) -> String {
    let mut out = String::from("<a:gsLst>");
    let fallback = [
        GradientStop::new(0.0, Color::rgb(0, 0, 0)),
        GradientStop::new(1.0, Color::rgb(0, 0, 0)),
    ];
    // A gradient needs two stops: one stop is a flat colour, none a black one.
    let list: Vec<GradientStop> = match list {
        [] => fallback.to_vec(),
        [one] => vec![
            GradientStop::new(0.0, one.color),
            GradientStop::new(1.0, one.color),
        ],
        many => many.to_vec(),
    };
    for s in &list {
        let _ = write!(
            out,
            "<a:gs pos=\"{}\">{}</a:gs>",
            pct(s.position, 0, 100_000),
            color(s.color, fade)
        );
    }
    out + "</a:gsLst>"
}

/// A fill element (`a:noFill`, `a:solidFill`, `a:gradFill`, `a:blipFill`), its colours
/// faded by `fade`.
pub(crate) fn fill(fill: &Fill, fade: f64, cx: &mut PartContext) -> String {
    match fill {
        Fill::None => "<a:noFill/>".to_owned(),
        Fill::Solid(c) => format!("<a:solidFill>{}</a:solidFill>", color(*c, fade)),
        Fill::Linear {
            stops: list,
            angle: deg,
        } => format!(
            "<a:gradFill rotWithShape=\"1\">{}<a:lin ang=\"{}\" scaled=\"0\"/></a:gradFill>",
            stops(list, fade),
            angle(*deg)
        ),
        Fill::Radial { stops: list } => format!(
            "<a:gradFill rotWithShape=\"1\">{}<a:path path=\"circle\">\
             <a:fillToRect l=\"50000\" t=\"50000\" r=\"50000\" b=\"50000\"/></a:path></a:gradFill>",
            stops(list, fade)
        ),
        Fill::Picture(p) => {
            let rid = cx.image(&p.image);
            let blip = blip(&rid, p.opacity * fade);
            let src = rect("a:srcRect", p.crop);
            let place = match p.tile {
                Some(scale) => {
                    let s = pct(scale, 1, 100_000_000);
                    format!("<a:tile tx=\"0\" ty=\"0\" sx=\"{s}\" sy=\"{s}\" flip=\"none\" algn=\"tl\"/>")
                }
                None => format!("<a:stretch>{}</a:stretch>", rect("a:fillRect", p.inset)),
            };
            format!("<a:blipFill dpi=\"0\" rotWithShape=\"1\">{blip}{src}{place}</a:blipFill>")
        }
    }
}

/// `a:blip` with an `a:alphaModFix` when see-through.
pub(crate) fn blip(rid: &str, opacity: f64) -> String {
    let amount = pct(opacity, 0, 100_000);
    if amount >= 100_000 {
        format!("<a:blip r:embed=\"{rid}\"/>")
    } else {
        format!("<a:blip r:embed=\"{rid}\"><a:alphaModFix amt=\"{amount}\"/></a:blip>")
    }
}

/// `a:srcRect` / `a:fillRect` with fractions per side (no attributes when all are 0).
pub(crate) fn rect(tag: &str, sides: [f64; 4]) -> String {
    let [l, t, r, b] = sides.map(|f| pct(f, -10_000_000, 10_000_000));
    if [l, t, r, b] == [0; 4] {
        return format!("<{tag}/>");
    }
    format!("<{tag} l=\"{l}\" t=\"{t}\" r=\"{r}\" b=\"{b}\"/>")
}

/// `a:effectLst` with the shadow and reflection, or nothing when there are none.
pub(crate) fn effects(shadow: Option<&Shadow>, reflection: Option<&Reflection>, fade: f64) -> String {
    if shadow.is_none() && reflection.is_none() {
        return String::new();
    }
    let mut out = String::from("<a:effectLst>");
    if let Some(s) = shadow {
        let _ = write!(out,
            "<a:outerShdw blurRad=\"{}\" dist=\"{}\" dir=\"{}\" algn=\"ctr\" rotWithShape=\"0\">{}</a:outerShdw>",
            emu(s.blur, 0, MAX_POSITIVE),
            emu(s.distance, 0, MAX_POSITIVE),
            angle(s.direction),
            color(s.color, fade)
        );
    }
    if let Some(r) = reflection {
        let _ = write!(
            out,
            "<a:reflection blurRad=\"0\" stA=\"{}\" stPos=\"0\" endA=\"0\" endPos=\"{}\" dist=\"{}\" \
             dir=\"5400000\" sy=\"-100000\" algn=\"bl\" rotWithShape=\"0\"/>",
            pct(r.opacity * fade, 0, 100_000),
            pct(r.reach, 0, 100_000),
            emu(r.distance, 0, MAX_POSITIVE)
        );
    }
    out + "</a:effectLst>"
}
