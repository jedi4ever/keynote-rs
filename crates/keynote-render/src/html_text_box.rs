//! A text box's frame and layout as CSS.
//!
//! The box has the stored frame size, also height 0: text is placed by vertical alignment
//! (top, centred on, or ending at the frame) and may overflow either way, as in Keynote. A
//! box of width 0 grows to its text from the stored point, up to the width of the slide, where it
//! wraps: to the right when the text is
//! left-aligned, both ways when centred, to the left when right-aligned. Shrink-to-fit boxes are marked `data-shrink`; the
//! viewer script makes their text smaller until it fits.

use std::fmt::Write as _;

use keynote::{Alignment, TextBlock, VerticalAlign};

/// `(style, class)` for a text box.
pub(crate) fn box_css(block: &TextBlock) -> (String, String) {
    let layout = block.layout.unwrap_or_default();
    let mut class = "box".to_owned();
    match layout.vertical {
        VerticalAlign::Top => {}
        VerticalAlign::Middle => class.push_str(" middle"),
        VerticalAlign::Bottom => class.push_str(" bottom"),
    }
    let mut css = String::new();
    let mut transform = String::new();
    match block.frame {
        Some(f) if f.width <= 0.0 => {
            class.push_str(" auto");
            let _ = write!(
                css,
                "left:{}px;top:{}px;height:{}px;",
                f.x,
                f.y,
                f.height.max(0.0)
            );
            // The box grows to the width of the slide (`--sw`), wherever it starts, then wraps.
            css.push_str("max-width:var(--sw);");
            match block
                .styled
                .first()
                .map(crate::html_direction::physical_alignment)
            {
                Some(Some(Alignment::Center)) => transform.push_str("translateX(-50%)"),
                Some(Some(Alignment::Right)) => transform.push_str("translateX(-100%)"),
                _ => {}
            }
        }
        Some(f) if block.layout.is_some() => {
            let _ = write!(
                css,
                "left:{}px;top:{}px;width:{}px;height:{}px;",
                f.x, f.y, f.width, f.height
            );
        }
        // Without a stored layout (Keynote 1-5) the frame is a minimum, text grows below it.
        Some(f) => {
            let _ = write!(
                css,
                "left:{}px;top:{}px;width:{}px;min-height:{}px;",
                f.x, f.y, f.width, f.height
            );
        }
        None => css.push_str("position:relative;"),
    }
    let turn = block.rotation % 360.0;
    if turn.abs() > 0.01 && (360.0 - turn.abs()) > 0.01 {
        let _ = write!(transform, " rotate({:.2}deg)", -turn);
    }
    if !transform.is_empty() {
        let _ = write!(css, "transform:{};", transform.trim_start());
    }
    if let Some([left, top, right, bottom]) = layout.insets {
        let _ = write!(css, "padding:{top}px {right}px {bottom}px {left}px;");
    }
    if layout.shrink_to_fit && block.frame.is_some_and(|f| f.width > 0.0 && f.height > 0.0) {
        class.push_str("\" data-shrink=\"1");
    }
    (css, class)
}

/// CSS of the box's text flow: equal columns filled one after the other (Keynote fills a
/// column to the box's height before the next; a box that grows balances them).
pub(crate) fn flow_css(block: &TextBlock) -> String {
    let Some(columns) = block.layout.and_then(|l| l.columns) else {
        return String::new();
    };
    let mut css = format!(
        "column-count:{};column-gap:{:.2}%;",
        columns.count,
        columns.gap * 100.0
    );
    if block.frame.is_some_and(|f| f.width > 0.0 && f.height > 0.0) {
        css.push_str("column-fill:auto;height:100%;");
    }
    css
}

/// A text box (built: paragraphs marked for builds; `paint`: a grown shape's fill).
pub(crate) fn block_html(
    block: &TextBlock,
    built: bool,
    paint: Option<&str>,
    url: &dyn Fn(&str) -> String,
    out: &mut String,
) {
    let opacity = crate::html_media::opacity_css(block.opacity);
    let (css, class) = box_css(block);
    let css = match paint {
        Some(p) => crate::html_grown_box::with_paint(&css, &class, p),
        None => css,
    };
    let flow = flow_css(block);
    let flow = if flow.is_empty() {
        String::new()
    } else {
        format!(" style=\"{flow}\"")
    };
    let _ = write!(
        out,
        "<div class=\"{class}\" style=\"{css}{opacity}\"><div class=\"flow\"{flow}>"
    );
    for (index, paragraph) in block.styled.iter().enumerate() {
        let mark = built.then_some(index);
        crate::html_paragraph::paragraph_html_marked(paragraph, mark, Some(url), out);
    }
    out.push_str("</div></div>");
}

#[cfg(test)]
mod tests {
    use super::*;
    use keynote::{Frame, Paragraph};

    fn zero_width(alignment: Option<Alignment>) -> String {
        let paragraph = Paragraph {
            alignment,
            ..Paragraph::default()
        };
        let frame = Frame {
            x: 444.0,
            y: 769.0,
            width: 0.0,
            height: 0.0,
        };
        let block = TextBlock {
            paragraphs: vec![String::new()],
            styled: vec![paragraph],
            frame: Some(frame),
            opacity: None,
            layout: None,
            rotation: 0.0,
            title: false,
        };
        box_css(&block).0
    }

    #[test]
    fn a_zero_width_box_grows_from_its_point_by_alignment() {
        assert!(zero_width(Some(Alignment::Center)).contains("transform:translateX(-50%);"));
        assert!(zero_width(Some(Alignment::Right)).contains("transform:translateX(-100%);"));
        assert!(!zero_width(Some(Alignment::Left)).contains("transform"));
        assert!(!zero_width(None).contains("transform"));
    }

    /// Keynote lets an auto-sizing box grow to the width of the slide, wherever it starts,
    /// and wraps there (own decks: a long link from x 102 wraps; a shorter one from x 911
    /// runs off the right edge in one line; a centred one 1870 wide stays on one line).
    #[test]
    fn a_zero_width_box_wraps_at_the_width_of_the_slide() {
        for alignment in [None, Some(Alignment::Center), Some(Alignment::Right)] {
            assert!(zero_width(alignment).contains("max-width:var(--sw);"));
        }
    }

    #[test]
    fn columns_fill_one_after_the_other_in_a_box_of_fixed_size() {
        let mut block = TextBlock::default();
        let columns = keynote::Columns { count: 2, gap: 0.05 };
        block.layout = Some(keynote::TextLayout {
            columns: Some(columns),
            ..keynote::TextLayout::default()
        });
        assert_eq!(flow_css(&block), "column-count:2;column-gap:5.00%;");
        block.frame = Some(Frame {
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 300.0,
        });
        assert!(flow_css(&block).ends_with("column-fill:auto;height:100%;"));
        assert_eq!(flow_css(&TextBlock::default()), "");
    }
}
