//! Paragraph layout and lists: alignment, spacing, indents, labels, tab stops.

use keynote::{Alignment, LineSpacingMode, ListLabel, TabAlignment, WritingDirection};
use pptx_writer::{Align, Bullet, Paragraph, Spacing, TabAlign, TabStop};

use crate::context::Context;
use crate::font::face;
use crate::units::{color, emu};
use crate::Loss;

/// Keynote's lines are about this much of the font size (as the HTML renderer's).
pub(crate) const NORMAL: f64 = 1.2;

/// The paragraphs of a text box or cell, `default_size` points where a run stores none.
/// Keynote keeps the larger of one paragraph's space after and the next one's space before
/// (the renderer's rule, ADR 0047), none above the first and below the last; PowerPoint
/// adds both, so the space before is what is left after the space above it.
pub(crate) fn paragraphs(
    ps: &[keynote::Paragraph],
    default_size: f64,
    fade: f64,
    cx: &mut Context,
) -> Vec<Paragraph> {
    let mut out = Vec::new();
    let mut above = 0.0;
    for (k, p) in ps.iter().enumerate() {
        let size = first_size(p, default_size);
        for _ in 0..p.blank_before.min(40) {
            out.push(Paragraph::new().end_size(size));
        }
        let before = if k == 0 {
            0.0
        } else {
            p.space_before.filter(|v| *v > 0.0).unwrap_or(0.0)
        };
        let after = if k + 1 == ps.len() {
            0.0
        } else {
            p.space_after.filter(|v| *v > 0.0).unwrap_or(0.0)
        };
        let mut para = paragraph(p, size, fade, cx);
        let gap = before.max(above) - above;
        if gap > 0.0 {
            para.space_before = Some(Spacing::Points(gap));
        }
        if after > 0.0 {
            para.space_after = Some(Spacing::Points(after));
        }
        above = after;
        out.push(para);
    }
    out
}

/// The size of the paragraph's first run, else `default`.
pub(crate) fn first_size(p: &keynote::Paragraph, default: f64) -> f64 {
    p.runs
        .first()
        .and_then(|r| r.style.size)
        .filter(|s| *s > 0.0)
        .unwrap_or(default)
}

fn paragraph(p: &keynote::Paragraph, size: f64, fade: f64, cx: &mut Context) -> Paragraph {
    let rtl = p.writing_direction() == WritingDirection::RightToLeft;
    let align = match p.alignment {
        Some(Alignment::Center) => Align::Center,
        Some(Alignment::Right) => Align::Right,
        Some(Alignment::Justified) => Align::Justify,
        Some(Alignment::Natural) | None if rtl => Align::Right,
        _ => Align::Left,
    };
    let mut para = Paragraph::new().align(align).right_to_left(rtl).end_size(size);
    para.runs = p
        .runs
        .iter()
        .map(|r| crate::run::run(r, size, fade, cx))
        .collect();
    para.line_spacing =
        p.line_spacing
            .filter(|v| *v > 0.0 && v.is_finite())
            .map(|v| match p.line_spacing_mode {
                LineSpacingMode::Relative => Spacing::Percent(v),
                LineSpacingMode::Exactly => Spacing::Points(v),
                LineSpacingMode::AtLeast => Spacing::Points(v.max(size * NORMAL)),
                LineSpacingMode::Between => Spacing::Points(v + size * NORMAL),
            });
    para.tabs = p
        .tab_stops
        .iter()
        .map(|t| {
            let align = match t.alignment {
                TabAlignment::Left => TabAlign::Left,
                TabAlignment::Center => TabAlign::Center,
                TabAlignment::Right => TabAlign::Right,
                TabAlignment::Decimal => TabAlign::Decimal,
            };
            TabStop::new(emu(t.position), align)
        })
        .collect();
    if p.right_indent.is_some_and(|v| v > 0.0) {
        cx.left_out.add(Loss::RightIndent, 1);
    }
    match &p.label {
        None => {
            let left = p.left_indent.filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0);
            let first = p.first_line_indent.filter(|v| v.is_finite()).unwrap_or(0.0);
            para = para.indents(emu(left), emu(first - left));
        }
        Some(label) => para = labelled(para, p, label, size, fade, cx),
    }
    para.level = u8::try_from(p.level.min(8)).unwrap_or(8);
    para
}

/// A list paragraph: the label hangs at the label indent, the text starts after the
/// label's stored width (6+), else the stored text indent (2-5), else about the label's
/// width (the HTML renderer's rule, ADR 0047).
fn labelled(
    mut para: Paragraph,
    p: &keynote::Paragraph,
    label: &ListLabel,
    size: f64,
    fade: f64,
    cx: &mut Context,
) -> Paragraph {
    let at = p.label_indent.filter(|v| v.is_finite()).unwrap_or(0.0).max(0.0);
    let gap = (0.6 + 0.6 * p.label_scale.unwrap_or(1.0)) * size;
    let text = match (p.label_width, p.text_indent) {
        (Some(w), _) if w > 0.0 => at + w * size,
        (_, Some(t)) if t > 0.0 => at + t,
        _ => at + gap,
    };
    para = para.indents(emu(text), emu(at - text));
    let label_color = p.label_color.as_ref().map(|c| {
        let c = color(c);
        c.with_alpha(c.alpha * fade)
    });
    let bullet = |character: &str| {
        let mut b = Bullet::char(character);
        b.font = p.label_font.as_deref().map(|f| face(f).family);
        b.color = label_color;
        b.size = p.label_scale.filter(|s| *s > 0.0);
        b
    };
    match label {
        ListLabel::Bullet(character) => para.bullet = Some(bullet(character)),
        ListLabel::Image(_) => {
            cx.left_out.add(Loss::PictureBullet, 1);
            para.bullet = Some(bullet("\u{2022}"));
        }
        // A formatted number (`3.`, `(iv)`) is text: the label, then a tab to where the
        // text starts.
        ListLabel::Number(number) => {
            let mut lead = para
                .runs
                .first()
                .cloned()
                .unwrap_or_else(|| pptx_writer::Run::new("").size(size));
            lead.text = format!("{number}\t");
            lead.link = None;
            if let Some(c) = label_color {
                lead.color = Some(c);
            }
            para.runs.insert(0, lead);
            para.tabs.insert(0, TabStop::new(emu(text), TabAlign::Left));
        }
    }
    para
}

#[cfg(test)]
#[path = "paragraph_tests.rs"]
mod tests;
