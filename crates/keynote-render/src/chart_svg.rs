//! The SVG being written for one chart: body, definitions and text, in coordinates local
//! to the chart's frame.

use std::fmt::Write;

use keynote::{CharStyle, Fill};

use crate::escape::escape;

/// Font size of chart text when its style does not say (Keynote 6+ charts so far).
pub(crate) const DEFAULT_FONT_SIZE: f64 = 12.0;

pub(crate) struct Svg<'a> {
    pub body: String,
    pub defs: String,
    pub url: &'a dyn Fn(&str) -> String,
}

/// Where text sits relative to its point.
#[derive(Clone, Copy)]
pub(crate) enum Anchor {
    Start,
    Middle,
    End,
}

/// Font size of `style`, else the default.
pub(crate) fn font_size(style: &CharStyle) -> f64 {
    style.size.filter(|s| *s > 0.0).unwrap_or(DEFAULT_FONT_SIZE)
}

/// Width of `text` at `size`: half an em per character (axis labels are short).
pub(crate) fn text_width(text: &str, size: f64) -> f64 {
    #[allow(clippy::cast_precision_loss)] // label lengths are small
    let chars = text.chars().count() as f64;
    chars * size * 0.5
}

impl Svg<'_> {
    pub(crate) fn paint(&mut self, fill: Option<&Fill>) -> String {
        crate::html_chart_paint::paint(fill, &mut self.defs, self.url)
    }

    /// `text` with its baseline at `y`, vertically centred on `y` when `centred`.
    pub(crate) fn text(&mut self, x: f64, y: f64, anchor: Anchor, style: &CharStyle, text: &str) {
        let size = font_size(style);
        let anchor = match anchor {
            Anchor::Start => "start",
            Anchor::Middle => "middle",
            Anchor::End => "end",
        };
        let color = style
            .color
            .as_ref()
            .map_or_else(|| "#000".to_owned(), crate::css_color::svg);
        let font = style
            .font
            .as_deref()
            .map_or_else(|| "font-family:sans-serif;".to_owned(), crate::fonts::font_css);
        let weight = if style.bold == Some(true) {
            "font-weight:bold;"
        } else {
            ""
        };
        let _ = write!(
            self.body,
            "<text x=\"{x:.2}\" y=\"{y:.2}\" text-anchor=\"{anchor}\" font-size=\"{size}\" fill=\"{color}\" style=\"{}{weight}\">",
            escape(&font)
        );
        // One line per stored line (a category name may hold a line break), 1.2 em apart.
        let lines: Vec<&str> = text.split(['\n', '\u{2028}']).collect();
        if lines.len() == 1 {
            self.body.push_str(&escape(text));
        } else {
            for (i, line) in lines.iter().enumerate() {
                let dy = if i == 0 { 0.0 } else { 1.2 * size };
                let _ = write!(
                    self.body,
                    "<tspan x=\"{x:.2}\" dy=\"{dy:.2}\">{}</tspan>",
                    escape(line)
                );
            }
        }
        self.body.push_str("</text>");
    }

    /// Text centred vertically on `y` (baseline a third of an em below).
    pub(crate) fn label(&mut self, x: f64, y: f64, anchor: Anchor, style: &CharStyle, text: &str) {
        #[allow(clippy::cast_precision_loss)] // few lines
        let above = text.split(['\n', '\u{2028}']).count().saturating_sub(1) as f64 * 0.6;
        self.text(x, y + font_size(style) * (0.35 - above), anchor, style, text);
    }
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Svg};

    #[test]
    fn line_breaks_become_lines_not_html_breaks() {
        let url = |e: &str| e.to_owned();
        let mut svg = Svg {
            body: String::new(),
            defs: String::new(),
            url: &url,
        };
        svg.label(
            10.0,
            50.0,
            Anchor::End,
            &keynote::CharStyle::default(),
            "Top\nBottom",
        );
        assert!(!svg.body.contains("<br"), "{}", svg.body);
        assert_eq!(svg.body.matches("<tspan").count(), 2, "{}", svg.body);
        // Centred on 50: the first line half a line above the single-line baseline.
        assert!(svg.body.contains("y=\"47.00\""), "{}", svg.body);
    }
}
