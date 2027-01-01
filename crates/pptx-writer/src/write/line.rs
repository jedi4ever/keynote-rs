//! DrawingML lines: width, colour, dashes, caps, end marks.

use std::fmt::Write as _;

use crate::write::paint::color;
use crate::write::xml::{emu, pct};
use crate::{Dash, Line, LineCap, LineEndKind, LineEndSize};

/// A line element named `tag` (`a:ln`, `a:lnL`...), `a:noFill` inside when `None`.
pub(crate) fn line(tag: &str, line: Option<&Line>, fade: f64) -> String {
    let Some(l) = line else {
        return format!("<{tag}><a:noFill/></{tag}>");
    };
    let width = emu(l.width, 0, 20_116_800);
    let cap = match l.cap {
        LineCap::Flat => "",
        LineCap::Round => " cap=\"rnd\"",
        LineCap::Square => " cap=\"sq\"",
    };
    let mut out = format!(
        "<{tag} w=\"{width}\"{cap}><a:solidFill>{}</a:solidFill>",
        color(l.color, fade)
    );
    out += &dash(&l.dash);
    if l.cap == LineCap::Round {
        out += "<a:round/>";
    }
    for (name, end) in [("a:headEnd", l.head), ("a:tailEnd", l.tail)] {
        if let Some(end) = end {
            let kind = match end.kind {
                LineEndKind::Triangle => "triangle",
                LineEndKind::Stealth => "stealth",
                LineEndKind::Diamond => "diamond",
                LineEndKind::Oval => "oval",
                LineEndKind::Arrow => "arrow",
            };
            let _ = write!(
                out,
                "<{name} type=\"{kind}\" w=\"{}\" len=\"{}\"/>",
                size(end.width),
                size(end.length)
            );
        }
    }
    out + &format!("</{tag}>")
}

fn size(s: LineEndSize) -> &'static str {
    match s {
        LineEndSize::Small => "sm",
        LineEndSize::Medium => "med",
        LineEndSize::Large => "lg",
    }
}

fn dash(d: &Dash) -> String {
    let preset = match d {
        Dash::Solid => return String::new(),
        Dash::Custom(pairs) if pairs.is_empty() => return String::new(),
        Dash::Custom(pairs) => {
            let mut out = String::from("<a:custDash>");
            for (on, off) in pairs {
                let _ = write!(
                    out,
                    "<a:ds d=\"{}\" sp=\"{}\"/>",
                    pct(*on, 1, 100_000_000),
                    pct(*off, 1, 100_000_000)
                );
            }
            return out + "</a:custDash>";
        }
        Dash::Dot => "dot",
        Dash::Dash => "dash",
        Dash::LongDash => "lgDash",
        Dash::DashDot => "dashDot",
        Dash::LongDashDot => "lgDashDot",
        Dash::LongDashDotDot => "lgDashDotDot",
        Dash::SystemDash => "sysDash",
        Dash::SystemDot => "sysDot",
        Dash::SystemDashDot => "sysDashDot",
        Dash::SystemDashDotDot => "sysDashDotDot",
    };
    format!("<a:prstDash val=\"{preset}\"/>")
}
