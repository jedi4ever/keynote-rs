//! The text properties of a table cell as CSS.

use std::fmt::Write;

use keynote::{Alignment, Cell};

use crate::fonts::font_css;

/// Font, size, weight, slant, colour and alignment of a cell's text.
pub(crate) fn text_css(cell: &Cell) -> String {
    let style = &cell.text_style;
    let mut css = style.font.as_deref().map(font_css).unwrap_or_default();
    if let Some(size) = style.size {
        let _ = write!(css, "font-size:{size}px;");
    }
    match style.bold {
        Some(true) => css.push_str("font-weight:700;"),
        Some(false) => css.push_str("font-weight:400;"),
        None => {}
    }
    if style.italic == Some(true) {
        css.push_str("font-style:italic;");
    }
    if let Some(c) = style.color {
        css.push_str(&crate::css_color::declarations("color", &[&c], &|paint| {
            paint(&c)
        }));
    }
    let align = match cell.alignment {
        Some(Alignment::Left) => "left",
        Some(Alignment::Right) => "right",
        Some(Alignment::Center) => "center",
        Some(Alignment::Justified) => "justify",
        Some(Alignment::Natural) | None => "",
    };
    if !align.is_empty() {
        let _ = write!(css, "text-align:{align};");
    }
    css
}
