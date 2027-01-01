//! DrawingML text: `txBody`, paragraphs and runs.

use std::fmt::Write as _;

use crate::write::paint::color;
use crate::write::rels::PartContext;
use crate::write::xml::{emu, esc, font_size, pct, whole};
use crate::{Align, Anchor, Autofit, Paragraph, Spacing, TabAlign, TextBody};

const MAX_MARGIN: i64 = 51_206_400;

/// A shape's text (`p:txBody`) with its box layout.
pub(crate) fn shape_body(t: &TextBody, fade: f64, cx: &mut PartContext) -> String {
    let anchor = match t.anchor {
        Anchor::Top => "t",
        Anchor::Middle => "ctr",
        Anchor::Bottom => "b",
    };
    let hi = i64::from(i32::MAX);
    let i = |v| emu(v, -hi, hi);
    let mut attrs = format!(
        " wrap=\"{}\" lIns=\"{}\" tIns=\"{}\" rIns=\"{}\" bIns=\"{}\"",
        if t.wrap { "square" } else { "none" },
        i(t.insets.left),
        i(t.insets.top),
        i(t.insets.right),
        i(t.insets.bottom)
    );
    if let Some((count, gap)) = t.columns {
        let _ = write!(
            attrs,
            " numCol=\"{}\" spcCol=\"{}\"",
            count.clamp(1, 16),
            emu(gap, 0, hi)
        );
    }
    let scale = if t.font_scale.is_finite() {
        t.font_scale.clamp(0.01, 1.0)
    } else {
        1.0
    };
    let fit = match t.autofit {
        Autofit::None => "<a:noAutofit/>".to_owned(),
        Autofit::Shape => "<a:spAutoFit/>".to_owned(),
        Autofit::Shrink if scale < 1.0 => {
            // ST_TextFontScalePercentOrPercentString: thousandths of a percent.
            format!("<a:normAutofit fontScale=\"{}\"/>", (scale * 100_000.0).round())
        }
        Autofit::Shrink => "<a:normAutofit/>".to_owned(),
    };
    let mut out =
        format!("<p:txBody><a:bodyPr{attrs} rtlCol=\"0\" anchor=\"{anchor}\">{fit}</a:bodyPr><a:lstStyle/>");
    out += &paragraphs(t, fade, cx);
    out + "</p:txBody>"
}

/// A table cell's text (`a:txBody`); its margins and anchor go on the cell.
pub(crate) fn cell_body(t: &TextBody, cx: &mut PartContext) -> String {
    format!(
        "<a:txBody><a:bodyPr/><a:lstStyle/>{}</a:txBody>",
        paragraphs(t, 1.0, cx)
    )
}

fn paragraphs(t: &TextBody, fade: f64, cx: &mut PartContext) -> String {
    if t.paragraphs.is_empty() {
        return "<a:p><a:endParaRPr lang=\"en-US\"/></a:p>".to_owned();
    }
    t.paragraphs.iter().map(|p| paragraph(p, fade, cx)).collect()
}

fn spacing(tag: &str, v: Spacing) -> String {
    match v {
        Spacing::Percent(f) => format!("<a:{tag}><a:spcPct val=\"{}\"/></a:{tag}>", pct(f, 0, 13_200_000)),
        Spacing::Points(p) => format!(
            "<a:{tag}><a:spcPts val=\"{}\"/></a:{tag}>",
            whole(p * 100.0, 0, 158_400)
        ),
    }
}

fn paragraph(p: &Paragraph, fade: f64, cx: &mut PartContext) -> String {
    let algn = match p.align {
        Align::Left => "l",
        Align::Center => "ctr",
        Align::Right => "r",
        Align::Justify => "just",
    };
    let mut attrs = format!(
        " marL=\"{}\" indent=\"{}\" algn=\"{algn}\"",
        emu(p.margin_left, 0, MAX_MARGIN),
        emu(p.indent, -MAX_MARGIN, MAX_MARGIN)
    );
    if p.level > 0 {
        let _ = write!(attrs, " lvl=\"{}\"", p.level.min(8));
    }
    if p.right_to_left {
        attrs += " rtl=\"1\"";
    }
    let mut out = format!("<a:p><a:pPr{attrs}>");
    for (tag, v) in [
        ("lnSpc", p.line_spacing),
        ("spcBef", p.space_before),
        ("spcAft", p.space_after),
    ] {
        if let Some(v) = v {
            out += &spacing(tag, v);
        }
    }
    match &p.bullet {
        None => out += "<a:buNone/>",
        Some(b) => {
            if let Some(c) = b.color {
                let _ = write!(out, "<a:buClr>{}</a:buClr>", color(c, fade));
            }
            if let Some(z) = b.size {
                let _ = write!(out, "<a:buSzPct val=\"{}\"/>", pct(z, 25_000, 400_000));
            }
            if let Some(f) = &b.font {
                let _ = write!(out, "<a:buFont typeface=\"{}\"/>", esc(f));
            }
            let ch = if b.character.is_empty() {
                "\u{2022}"
            } else {
                &b.character
            };
            let _ = write!(out, "<a:buChar char=\"{}\"/>", esc(ch));
        }
    }
    if !p.tabs.is_empty() {
        out += "<a:tabLst>";
        for t in &p.tabs {
            let algn = match t.align {
                TabAlign::Left => "l",
                TabAlign::Center => "ctr",
                TabAlign::Right => "r",
                TabAlign::Decimal => "dec",
            };
            let hi = i64::from(i32::MAX);
            let _ = write!(
                out,
                "<a:tab pos=\"{}\" algn=\"{algn}\"/>",
                emu(t.position, -hi, hi)
            );
        }
        out += "</a:tabLst>";
    }
    out += "</a:pPr>";
    for r in &p.runs {
        out += &crate::write::run::run(r, fade, cx);
    }
    let size = p.end_size.or_else(|| p.runs.last().and_then(|r| r.size));
    let sz = size
        .map(|z| format!(" sz=\"{}\"", font_size(z)))
        .unwrap_or_default();
    out + &format!("<a:endParaRPr lang=\"en-US\"{sz}/></a:p>")
}
