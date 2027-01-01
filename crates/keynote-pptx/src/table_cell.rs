//! One table cell: text (rich paragraphs, else the value as Keynote shows it), fill,
//! borders, padding and vertical alignment.

use keynote::{Alignment, Cell, Stroke, VerticalAlign};
use pptx_writer::{Align, Anchor, Borders, Fill, Insets, TextBody};

use crate::context::Context;
use crate::paragraph::paragraphs;
use crate::units::emu;

/// Table text that stores no size: the renderer's default.
const CELL_SIZE: f64 = 14.0;
/// Cell padding when none is stored (the renderer's `2px 4px`).
const PADDING: [f64; 4] = [4.0, 2.0, 4.0, 2.0];

/// `edges`: left, right, top, bottom grid-line segments; `size`: the cell's width and
/// height in points (spans included).
pub(crate) fn cell(
    cell: &Cell,
    edges: Option<[Option<&Stroke>; 4]>,
    size: (f64, f64),
    cx: &mut Context,
) -> pptx_writer::Cell {
    let default = cell.text_style.size.filter(|s| *s > 0.0).unwrap_or(CELL_SIZE);
    let mut paras = if cell.paragraphs.is_empty() {
        let shown = cell.shown_text();
        if shown.is_empty() {
            Vec::new()
        } else {
            let run = keynote::Run {
                text: shown,
                style: cell.text_style.clone(),
                link: None,
                picture: None,
            };
            let p = keynote::Paragraph {
                runs: vec![run],
                alignment: cell.alignment,
                ..keynote::Paragraph::default()
            };
            paragraphs(&[p], default, 1.0, cx)
        }
    } else {
        paragraphs(&cell.paragraphs, default, 1.0, cx)
    };
    // The cell style's alignment holds where a paragraph stores its own left alignment only
    // by default.
    if let Some(a) = cell.alignment {
        let align = match a {
            Alignment::Center => Align::Center,
            Alignment::Right => Align::Right,
            Alignment::Justified => Align::Justify,
            Alignment::Left | Alignment::Natural => Align::Left,
        };
        for p in paras.iter_mut().filter(|p| p.align == Align::Left) {
            p.align = align;
        }
    }
    let [l, t, r, b] = cell.padding.unwrap_or(PADDING);
    let mut text = TextBody::new().insets(Insets::new(emu(l), emu(t), emu(r), emu(b)));
    text.paragraphs = paras;
    let fill = cell
        .fill
        .as_ref()
        .map_or(Fill::None, |f| crate::paint::fill(f, size.0, size.1, cx));
    let line = |s: Option<&Stroke>| s.map(crate::paint::line);
    let borders = edges.map_or_else(Borders::default, |[left, right, top, bottom]| Borders {
        left: line(left),
        right: line(right),
        top: line(top),
        bottom: line(bottom),
    });
    let anchor = match cell.vertical.unwrap_or_default() {
        VerticalAlign::Top => Anchor::Top,
        VerticalAlign::Middle => Anchor::Middle,
        VerticalAlign::Bottom => Anchor::Bottom,
    };
    pptx_writer::Cell {
        text,
        fill,
        borders,
        anchor,
    }
}
