//! DrawingML runs: character properties (`a:rPr`), text and line breaks.

use std::fmt::Write as _;

use crate::write::paint::color;
use crate::write::rels::PartContext;
use crate::write::xml::{esc, font_size, pct, whole};
use crate::{Caps, Run, Strike, Underline};

/// A run's character properties (`a:rPr`).
fn properties(r: &Run, fade: f64, cx: &mut PartContext) -> String {
    let lang = r.lang.as_deref().map_or_else(|| "en-US".to_owned(), esc);
    let mut attrs = format!(" lang=\"{lang}\"");
    if let Some(z) = r.size {
        let _ = write!(attrs, " sz=\"{}\"", font_size(z));
    }
    if r.bold {
        attrs += " b=\"1\"";
    }
    if r.italic {
        attrs += " i=\"1\"";
    }
    attrs += match r.underline {
        Underline::None => "",
        Underline::Single => " u=\"sng\"",
        Underline::Double => " u=\"dbl\"",
    };
    attrs += match r.strike {
        Strike::None => "",
        Strike::Single => " strike=\"sngStrike\"",
        Strike::Double => " strike=\"dblStrike\"",
    };
    attrs += match r.caps {
        Caps::None => "",
        Caps::All => " cap=\"all\"",
        Caps::Small => " cap=\"small\"",
    };
    if let Some(s) = r.letter_spacing {
        let _ = write!(attrs, " spc=\"{}\"", whole(s * 100.0, -400_000, 400_000));
    }
    if let Some(b) = r.baseline {
        let _ = write!(attrs, " baseline=\"{}\"", pct(b, -10_000_000, 10_000_000));
    }
    let mut kids = String::new();
    if let Some(c) = r.color {
        let _ = write!(kids, "<a:solidFill>{}</a:solidFill>", color(c, fade));
    }
    if let Some(c) = r.highlight {
        let _ = write!(kids, "<a:highlight>{}</a:highlight>", color(c, 1.0));
    }
    if let Some(f) = &r.font {
        let f = esc(f);
        let _ = write!(
            kids,
            "<a:latin typeface=\"{f}\"/><a:ea typeface=\"{f}\"/><a:cs typeface=\"{f}\"/>"
        );
    }
    if let Some(url) = &r.link {
        let _ = write!(kids, "<a:hlinkClick r:id=\"{}\"/>", cx.link(url));
    }
    format!("<a:rPr{attrs}>{kids}</a:rPr>")
}

/// A run split at its line breaks (`a:br`), each piece with the run's properties.
pub(crate) fn run(r: &Run, fade: f64, cx: &mut PartContext) -> String {
    let rpr = properties(r, fade, cx);
    let mut out = String::new();
    for (k, piece) in r.text.split(['\n', '\u{2028}']).enumerate() {
        if k > 0 {
            let _ = write!(out, "<a:br>{rpr}</a:br>");
        }
        let text = esc(&piece.replace('\r', ""));
        if !text.is_empty() {
            let _ = write!(out, "<a:r>{rpr}<a:t>{text}</a:t></a:r>");
        }
    }
    out
}
