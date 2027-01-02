//! Movies and sounds: the file embedded with its poster; without a playable file the
//! poster alone, as a picture.

use keynote::Media;
use pptx_writer::{Image, Item, Movie, Picture};

use crate::context::Context;
use crate::units::media_transform;
use crate::Loss;

/// One-pixel grey PNG: the poster of a movie that stores none.
const GREY_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 58,
    126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 8, 215, 99, 104, 0, 0, 0, 130, 0, 129, 221, 67, 106, 244, 0,
    0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

pub(crate) fn movie(m: &Media, cx: &mut Context) -> Option<Item> {
    let visible = m.visible_frame()?;
    let poster = m.poster.as_deref().and_then(|p| cx.image(p));
    // Keynote 2-5 reference movies point at the real file (`Media::playable`).
    let file = m.playable().and_then(|e| cx.media(e));
    let place = media_transform(m, &visible);
    match (file, poster) {
        (Some(file), poster) => {
            let poster = poster.or_else(|| Image::new(GREY_PNG).ok())?;
            let mut movie = Movie::new(place, file, poster);
            movie.description.clone_from(&m.info.description);
            Some(Item::Movie(movie))
        }
        (None, Some(poster)) => {
            cx.left_out.add(Loss::Movie, 1);
            Some(Item::Picture(Picture::new(place, poster)))
        }
        (None, None) => {
            cx.left_out.add(Loss::Movie, 1);
            None
        }
    }
}
