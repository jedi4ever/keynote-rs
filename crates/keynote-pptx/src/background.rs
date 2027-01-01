//! Slide backgrounds: the slide's own, else its master's (the model already resolved it).

use pptx_writer::{Color, Fill, Item, Shape, Transform};

use crate::context::Context;
use crate::units::emu;

/// The background fill (`None` for the master's white), and a shape to draw first.
///
/// Keynote shows tiled pictures over black, where their pixels are see-through. A
/// DrawingML background has one fill, so a tiled background is black with the tiles on a
/// slide-sized rectangle under every object.
pub(crate) fn background(fill: Option<&keynote::Fill>, cx: &mut Context) -> (Option<Fill>, Option<Item>) {
    let (width, height) = (cx.size.width, cx.size.height);
    let Some(f) = fill else { return (None, None) };
    let painted = crate::paint::fill(f, width, height, cx);
    let repeats = matches!(
        f,
        keynote::Fill::Image {
            scale: keynote::PictureScale::Tile,
            ..
        }
    );
    match painted {
        Fill::Picture(_) if repeats => {
            let whole = Transform::new(emu(0.0), emu(0.0), emu(width), emu(height));
            let mut tiles = Shape::rect(whole).fill(painted);
            tiles.name = Some("Background tiles".into());
            (Some(Fill::solid(Color::rgb(0, 0, 0))), Some(Item::Shape(tiles)))
        }
        other => (Some(other), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::testing::with_context;

    fn picture(scale: keynote::PictureScale) -> keynote::Fill {
        keynote::Fill::Image {
            entry: Some("pic.png".into()),
            tile: false,
            scale,
            size: Some(keynote::Size {
                width: 512.0,
                height: 768.0,
            }),
            asset: None,
            tint: None,
        }
    }

    #[test]
    fn a_picture_background_is_scaled_to_the_slide() {
        let fit = picture(keynote::PictureScale::Fit);
        let (Some(Fill::Picture(p)), None) = with_context(|cx| background(Some(&fit), cx)) else {
            panic!()
        };
        assert_eq!(
            p.inset.map(|v| format!("{v:.2}")),
            ["0.25", "0.00", "0.25", "0.00"]
        );
        assert!(matches!(with_context(|cx| background(None, cx)), (None, None)));
    }

    #[test]
    fn tiles_lie_over_black_on_a_slide_sized_rectangle() {
        let (fill, shape) = with_context(|cx| background(Some(&picture(keynote::PictureScale::Tile)), cx));
        assert!(matches!(fill, Some(Fill::Solid(c)) if (c.red, c.green, c.blue) == (0, 0, 0)));
        let Some(Item::Shape(tiles)) = shape else { panic!() };
        assert_eq!(
            (
                tiles.transform.width.to_points(),
                tiles.transform.height.to_points()
            ),
            (1024.0, 768.0)
        );
        assert!(matches!(&tiles.fill, Fill::Picture(p) if p.tile.is_some()));
    }
}
