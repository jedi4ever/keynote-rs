//! Pictures and movies of Keynote 1-5 slides (facts: `docs/format/apxl.md`, "Media"):
//! Keynote 2-3 `sf:image` (`sf:binary/sf:data`), Keynote 4-5 `sf:media` holding
//! `sf:image-media` or `sf:movie-media`; movies name their file in `sf:main-movie` (or
//! `sf:main-movie-ref`) and their still in `sf:poster-image`. Data elements may be
//! `sf:data-ref`s.

use crate::apxl_drawables::Context;
use crate::apxl_geometry::{geometry_frame, own_frame, Ids};
use crate::xml_tree::Element;
use crate::{Frame, Media, MediaKind};

const MAX_DEPTH: usize = 32;

/// Media in a drawable (a media element, or a group holding them), in document order.
/// Group children are positioned relative to their group from Keynote 3 on.
pub(crate) fn collect_media(context: &Context<'_, '_>, drawable: &Element, out: &mut Vec<Media>) {
    walk(context, drawable, out, (0.0, 0.0), 0);
}

fn walk(
    context: &Context<'_, '_>,
    element: &Element,
    out: &mut Vec<Media>,
    offset: (f64, f64),
    depth: usize,
) {
    match element.name.as_str() {
        "image" | "media" => out.extend(read(element, context.ids).map(|mut m| {
            m.opacity = crate::apxl_style_props::drawable_opacity(context.styles, element);
            let paint = crate::apxl_shape_style::paint(context, element);
            (m.shadow, m.reflection) = (paint.shadow, paint.reflection);
            m.info.locked = crate::apxl_shape_style::locked(element);
            m.frame = m.frame.map(|f| Frame {
                x: f.x + offset.0,
                y: f.y + offset.1,
                ..f
            });
            m
        })),
        "group" if depth < MAX_DEPTH => {
            let group = own_frame(element, context.ids).filter(|_| context.relative_groups);
            let origin = group.map_or(offset, |g| (offset.0 + g.x, offset.1 + g.y));
            for child in element.elements() {
                walk(context, child, out, origin, depth + 1);
            }
        }
        _ => {}
    }
}

fn read<'a>(element: &'a Element, ids: &Ids<'a>) -> Option<Media> {
    let frame = own_frame(element, ids);
    let turn = crate::apxl_shape::transform(element.child("geometry"));
    // The mask is stored on the slide with an angle of its own.
    let mask = element.child("crop-geometry");
    let mask_angle = crate::apxl_shape::transform(mask).2;
    let local = mask.and_then(geometry_frame).zip(frame).map(|(c, f)| {
        let (f, c) = crate::media_mask::on_slide(f, turn.2, c, mask_angle);
        (f, crate::media_mask::local_mask(f, turn.2, c, mask_angle))
    });
    let frame = local.map(|l| l.0).or(frame);
    let (crop, mask_turn) = (local.map(|l| l.1 .0), local.map_or(0.0, |l| l.1 .1));
    // A second use of the same movie names it with `sf:main-movie-ref` (Keynote 2-4).
    let main_movie = element.find("main-movie").or_else(|| {
        let reference = element.find("main-movie-ref")?;
        ids.get(reference.attribute("IDREF")?)
    });
    if let Some(movie) = main_movie {
        let poster = element.find("poster-image").and_then(|p| data_path(p, ids));
        // The file as inserted: what the (reference) main movie points at.
        let entry = movie.attribute("path").map(str::to_owned);
        let other = element.find("other-datas").and_then(|d| data_path(d, ids));
        let source = other.filter(|s| Some(s) != entry.as_ref());
        return Some(Media {
            kind: MediaKind::Movie,
            frame,
            entry,
            poster,
            crop,
            playback: element.find("movie-media").map(playback),
            opacity: None,
            shadow: None,
            cutout: None,
            source,
            reflection: None,
            info: crate::ObjectInfo::default(),
            flip: (turn.0, turn.1),
            rotation: turn.2,
            baseline: None,
            mask_turn,
        });
    }
    // What Keynote shows: the adjusted picture (`filtered`, else `leveled`), else the original.
    let holder = ["filtered", "leveled", "unfiltered", "unfiltered-ref", "binary"]
        .iter()
        .find_map(|name| element.find(name))
        .unwrap_or(element);
    let entry = data_path(holder, ids)?;
    Some(Media {
        kind: MediaKind::Image,
        frame,
        entry: Some(entry),
        poster: None,
        crop,
        playback: None,
        opacity: None,
        shadow: None,
        cutout: crate::apxl_cutout::cutout(element, frame),
        source: None,
        reflection: None,
        info: crate::ObjectInfo::default(),
        flip: (turn.0, turn.1),
        rotation: turn.2,
        baseline: None,
        mask_turn,
    })
}

/// The `path` of the first `data` below `element`, following `*-ref`s (`data-ref`,
/// `unfiltered-ref`, ...).
pub(crate) fn data_path<'a>(element: &'a Element, ids: &Ids<'a>) -> Option<String> {
    let mut stack = vec![element];
    let mut steps = 0;
    while let Some(e) = stack.pop() {
        steps += 1;
        if steps > 10_000 {
            return None;
        }
        match e.name.as_str() {
            "data" => return e.attribute("path").map(str::to_owned),
            name if name.ends_with("-ref") => stack.extend(e.attribute("IDREF").and_then(|id| ids.get(id))),
            _ => stack.extend(e.elements().collect::<Vec<_>>().into_iter().rev()),
        }
    }
    None
}

/// `sf:movie-media` attributes: `sf:looping` (`no`, `yes`, `palindrome`), `sf:volume`,
/// `sf:muted`, `sf:start-time` and `sf:end-time` in the movie's own time units.
fn playback(media: &Element) -> crate::Playback {
    let units = |name: &str| media.attribute(name).and_then(|v| v.parse::<u64>().ok());
    let (start, end) = (units("start-time"), units("end-time"));
    crate::Playback {
        repeat: match media.attribute("looping") {
            Some("yes") => crate::Repeat::Loop,
            Some("palindrome") => crate::Repeat::BackAndForth,
            _ => crate::Repeat::None,
        },
        volume: media.attribute("volume").and_then(|v| v.parse().ok()),
        muted: media.attribute("muted") == Some("true"),
        movie_units: (start.is_some() || end.is_some()).then_some((start, end)),
        ..crate::Playback::default()
    }
}
