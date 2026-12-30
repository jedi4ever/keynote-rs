//! A text box's frame and layout as CSS.
//!
//! The box has the stored frame size, also height 0: text is placed by vertical alignment
//! (top, centred on, or ending at the frame) and may overflow either way, as in Keynote. A
//! box of width 0 grows to its text. Shrink-to-fit boxes are marked `data-shrink`; the
//! viewer script makes their text smaller until it fits.

use std::fmt::Write as _;

use keynote::{TextBlock, VerticalAlign};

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
        let _ = write!(css, "transform:rotate({:.2}deg);", -turn);
    }
    if let Some([left, top, right, bottom]) = layout.insets {
        let _ = write!(css, "padding:{top}px {right}px {bottom}px {left}px;");
    }
    if layout.shrink_to_fit && block.frame.is_some_and(|f| f.width > 0.0 && f.height > 0.0) {
        class.push_str("\" data-shrink=\"1");
    }
    (css, class)
}
