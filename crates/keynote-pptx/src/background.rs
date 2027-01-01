//! Slide backgrounds: the slide's own, else its master's (the model already resolved it).

use pptx_writer::Fill;

use crate::context::Context;

/// The background fill, or `None` for the master's white.
pub(crate) fn background(fill: Option<&keynote::Fill>, cx: &mut Context) -> Option<Fill> {
    let (width, height) = (cx.size.width, cx.size.height);
    fill.map(|f| crate::paint::fill(f, width, height, cx))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::testing::with_context;

    #[test]
    fn a_picture_background_is_scaled_to_the_slide() {
        let picture = keynote::Fill::Image {
            entry: Some("pic.png".into()),
            tile: false,
            scale: keynote::PictureScale::Fit,
            size: Some(keynote::Size {
                width: 512.0,
                height: 768.0,
            }),
            asset: None,
        };
        let Some(Fill::Picture(p)) = with_context(|cx| background(Some(&picture), cx)) else {
            panic!()
        };
        assert_eq!(
            p.inset.map(|v| format!("{v:.2}")),
            ["0.25", "0.00", "0.25", "0.00"]
        );
        assert!(with_context(|cx| background(None, cx)).is_none());
    }
}
