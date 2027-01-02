//! Pictures (3005) and movies (3007) of Keynote 6+ slides (facts: `docs/format/keynote-iwa.md`,
//! "Media"). Data ids resolve through the package metadata (11006 field 4).

use std::collections::HashMap;

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::{iwa_geometry, Media, MediaKind, PathOp};

pub(crate) const IMAGE_TYPE: u32 = 3005;
pub(crate) const MOVIE_TYPE: u32 = 3007;
const MASK_TYPE: u32 = 3006;
const METADATA_TYPE: u32 = 11006;

/// Data id -> package entry, for data stored in the package.
#[derive(Default)]
pub(crate) struct DataMap(HashMap<u64, String>, HashMap<u64, String>);

impl DataMap {
    /// Metadata field 4 entries `{1: id, 3: file name, 4: stored name}`; the data is
    /// `Data/<stored name>` (or `Data/<file name>`), kept only when the package has it.
    pub(crate) fn read(store: &ObjectStore, exists: &dyn Fn(&str) -> bool) -> Self {
        let mut map = HashMap::new();
        let mut assets = HashMap::new();
        let metadata = store
            .objects()
            .filter(|o| o.type_id() == Some(METADATA_TYPE))
            .find_map(|o| o.message(0));
        for entry in metadata.iter().flat_map(|m| m.repeated_messages(4)) {
            let Some(id) = entry.varint(1) else { continue };
            let candidates = [entry.string(4), entry.string(3)];
            let found = candidates
                .into_iter()
                .flatten()
                .map(|n| format!("Data/{n}"))
                .find(|n| exists(n));
            if let Some(name) = found {
                map.insert(id, name);
            } else if let Some(asset) = entry.string(5) {
                // Not in the package: a picture of the application's theme, by its name there.
                assets.insert(id, asset.to_owned());
            }
        }
        Self(map, assets)
    }

    pub(crate) fn by_id(&self, id: u64) -> Option<String> {
        self.0.get(&id).cloned()
    }

    pub(crate) fn entry(&self, message: &Message<'_>, field: u32) -> Option<String> {
        self.0.get(&message.message(field)?.varint(1)?).cloned()
    }

    /// The theme asset a data reference names when its data is not in the package.
    pub(crate) fn asset(&self, message: &Message<'_>, field: u32) -> Option<String> {
        self.asset_by_id(message.message(field)?.varint(1)?)
    }

    /// The theme asset data record `id` names when its data is not in the package.
    pub(crate) fn asset_by_id(&self, id: u64) -> Option<String> {
        self.1.get(&id).cloned()
    }
}

/// A picture: field 1 drawable (geometry), data in field 11, else 12 (both observed on
/// nearly every picture), field 5 the mask (3006) whose geometry is the visible part. A
/// picture with image adjustments (field 14) is shown as its adjusted data (field 15).
pub(crate) fn image(store: &ObjectStore, message: &Message<'_>, data: &DataMap, offset: (f64, f64)) -> Media {
    let frame = iwa_geometry::drawable_frame(message).map(|f| iwa_geometry::shifted(f, offset));
    let turn = iwa_geometry::drawable_turn(message);
    // The mask's frame and angle are in the picture's own, unturned space.
    let mask = message.message(5).and_then(|r| r.varint(1)).and_then(|id| {
        store
            .get(id)
            .filter(|o| o.type_id() == Some(MASK_TYPE))?
            .message(0)
    });
    let crop = mask.as_ref().and_then(iwa_geometry::drawable_frame);
    let mask_turn = mask.map_or(0.0, |m| {
        crate::media_mask::signed(iwa_geometry::drawable_turn(&m).1)
    });
    let entry = [15, 11, 12]
        .into_iter()
        .find_map(|field| data.entry(message, field));
    Media {
        kind: MediaKind::Image,
        frame,
        entry,
        poster: None,
        crop,
        playback: None,
        opacity: crate::iwa_opacity::opacity(store, crate::iwa_opacity::style_ref(message, false)),
        shadow: crate::iwa_shadow::shadow(store, crate::iwa_opacity::style_ref(message, false)),
        cutout: cutout(message, frame),
        source: None,
        reflection: crate::iwa_object_info::reflection(store, crate::iwa_opacity::style_ref(message, false)),
        info: crate::iwa_object_info::info(message.message(1).as_ref()),
        flip: (turn.0, false),
        rotation: turn.1,
        baseline: message.float(102).map(f64::from),
        mask_turn,
    }
}

/// Instant Alpha: field 10 is the outline of what stays visible, in the picture's own
/// pixels (field 9 is its pixel size); scaled here to the frame.
fn cutout(message: &Message<'_>, frame: Option<crate::Frame>) -> Option<Vec<PathOp>> {
    let path = crate::iwa_shape_path::elements(&message.message(10)?);
    let (frame, pixels) = (frame?, message.message(9)?);
    let (wide, high) = (f64::from(pixels.float(1)?), f64::from(pixels.float(2)?));
    if path.is_empty() || wide <= 0.0 || high <= 0.0 {
        return None;
    }
    let (sx, sy) = (frame.width / wide, frame.height / high);
    let scaled = path.iter().map(|op| match *op {
        PathOp::Move(x, y) => PathOp::Move(x * sx, y * sy),
        PathOp::Line(x, y) => PathOp::Line(x * sx, y * sy),
        PathOp::Curve(ax, ay, bx, by, x, y) => {
            PathOp::Curve(ax * sx, ay * sy, bx * sx, by * sy, x * sx, y * sy)
        }
        PathOp::Close => PathOp::Close,
    });
    Some(scaled.collect())
}

/// A movie: field 1 drawable, field 14 the movie data, field 15 the poster picture; field 3
/// the start and field 4 the end in seconds, field 24 the repeat (0 none, 1 loop, 2 back
/// and forth), field 28 start automatically. Private-set census: 1,861 movies with data,
/// field 28 set on 1,761.
pub(crate) fn movie(store: &ObjectStore, message: &Message<'_>, data: &DataMap, offset: (f64, f64)) -> Media {
    let frame = iwa_geometry::drawable_frame(message).map(|f| iwa_geometry::shifted(f, offset));
    let turn = iwa_geometry::drawable_turn(message);
    Media {
        kind: MediaKind::Movie,
        frame,
        entry: data.entry(message, 14),
        poster: data.entry(message, 15),
        crop: None,
        playback: Some(crate::Playback {
            start: message.float(3).map(f64::from).filter(|s| *s > 0.0),
            end: message.float(4).map(f64::from).filter(|e| *e > 0.0),
            repeat: match message.varint(24) {
                Some(1) => crate::Repeat::Loop,
                Some(2) => crate::Repeat::BackAndForth,
                _ => crate::Repeat::None,
            },
            autoplay: message.varint(28).map(|v| v != 0),
            ..crate::Playback::default()
        }),
        opacity: crate::iwa_opacity::opacity(store, movie_style(message)),
        shadow: crate::iwa_shadow::shadow(store, movie_style(message)),
        cutout: None,
        source: None,
        reflection: crate::iwa_object_info::reflection(store, movie_style(message)),
        info: crate::iwa_object_info::info(message.message(1).as_ref()),
        flip: (turn.0, false),
        rotation: turn.1,
        baseline: None,
        mask_turn: 0.0,
    }
}

/// A movie's style (3016) is referenced from field 19 (field 3, the style of a picture, is
/// a movie's start time).
fn movie_style(message: &Message<'_>) -> Option<u64> {
    message.message(19)?.varint(1)
}
