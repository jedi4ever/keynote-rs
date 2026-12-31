//! Keynote 6+ shapes (2011): path, fill, stroke and opacity from the shape style
//! (facts: `docs/format/keynote-iwa.md`, "Shapes").
//!
//! Shape style (2025) field 1 -> 11 properties: 1 fill, 2 stroke `{1: colour, 2: width,
//! 6: pattern {1: type (0 dashed, 1 solid, 2 none), 3: count, 4: dashes}}`, 3 opacity. Nearest set
//! value along the parents (1 -> 1 -> 3) wins.

use iwork_core::protobuf::Message;
use iwork_core::ObjectStore;

use crate::iwa_media::DataMap;
use crate::iwa_opacity::SHAPE_STYLE_TYPE;
use crate::iwa_shape_path::{natural_path, rectangle};
use crate::iwa_shape_turn::place;
use crate::{Shape, Stroke};

const MAX_PARENTS: usize = 16;

pub(crate) const SHAPE_TYPE: u32 = 2011;
/// A connection line: laid out as a shape, with path source field 7.
pub(crate) const LINE_TYPE: u32 = 3009;

fn properties(store: &ObjectStore, id: Option<u64>) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut next = id;
    for _ in 0..MAX_PARENTS {
        let Some(style) = next
            .and_then(|id| store.get(id))
            .filter(|o| o.type_id() == Some(SHAPE_STYLE_TYPE))
            .and_then(|o| o.message(0))
        else {
            break;
        };
        let Some(graphic) = style.message(1) else { break };
        out.extend(graphic.message(11));
        next = graphic
            .message(1)
            .and_then(|i| i.message(3))
            .and_then(|r| r.varint(1));
    }
    out
}

/// A stroke (also a table cell border); `None` for the empty pattern or no width.
pub(crate) fn stroke(message: &Message<'_>) -> Option<Stroke> {
    // Pattern `{1: type (0 dashed, 1 solid, 2 none), 3: dash count, 4: dashes}`.
    let pattern = message.message(6);
    let kind = pattern.as_ref().and_then(|p| p.varint(1)).unwrap_or(1);
    if kind == 2 {
        return None;
    }
    let color = crate::iwa_fill::color(&message.message(1)?)?;
    let width = message.float(2).map_or(1.0, f64::from);
    if width <= 0.0 {
        return None;
    }
    let dashes = pattern
        .filter(|_| kind == 0)
        .map(|p| {
            let count = p
                .varint(3)
                .and_then(|c| usize::try_from(c).ok())
                .unwrap_or(usize::MAX);
            p.packed_floats(4)
                .into_iter()
                .take(count)
                .map(|d| f64::from(d) * width)
                .collect()
        })
        .unwrap_or_default();
    // Cap (field 3): 0 butt, 1 round, 2 square.
    let round = message.varint(3) == Some(1);
    Some(Stroke {
        color,
        width,
        dashes,
        round,
        start: None,
        end: None,
    })
}

/// The shape drawn by shape message `message` (field 1: drawable 1 geometry, 2 style,
/// 3 path source; field 6 = 1 for a text box), placed with `frame`. A shape without fill and
/// stroke draws nothing but is kept, unless it is a text box.
pub(crate) fn read(
    store: &ObjectStore,
    message: &Message<'_>,
    data: &DataMap,
    frame: crate::Frame,
) -> Option<Shape> {
    let shape = message.message(1)?;
    let props = properties(store, shape.message(2).and_then(|r| r.varint(1)));
    // The first properties message that has the field decides (an empty fill message = none).
    let fill = props
        .iter()
        .find_map(|p| p.message(1))
        .and_then(|f| crate::iwa_fill::fill(&f, data));
    let mut stroke = props.iter().find_map(|p| p.message(2)).and_then(|s| stroke(&s));
    if let Some(line) = stroke.as_mut() {
        // Line ends: 6 end, 7 start (the first properties message with the field decides).
        let mark = |field| {
            props
                .iter()
                .find_map(|p| p.message(field))
                .and_then(|m| crate::iwa_line_end::iwa_line_end(&m))
        };
        (line.end, line.start) = (mark(6), mark(7));
    }
    // Shape field 6 = 1: a text box; unpainted, it is only its text.
    if message.varint(6) == Some(1) && fill.is_none() && stroke.is_none() {
        return None;
    }
    let opacity = props
        .iter()
        .find_map(|p| p.float(3))
        .map(f64::from)
        .filter(|o| *o < 0.999);
    let source = shape.message(3);
    // Geometry (drawable field 1): 3 flags (4 = flipped horizontally), 4 angle in degrees.
    let geometry = shape.message(1).and_then(|d| d.message(1));
    let flipped = geometry
        .as_ref()
        .and_then(|g| g.varint(3))
        .is_some_and(|f| f & 4 != 0);
    let degrees = geometry.as_ref().and_then(|g| g.float(4)).map_or(0.0, f64::from);
    let own = source.as_ref().map_or((false, false), |s| {
        (s.varint(1) == Some(1), s.varint(2) == Some(1))
    });
    let flip = (flipped ^ own.0, own.1);
    let (natural, size, kind) = source.as_ref().and_then(natural_path).unwrap_or_else(|| {
        (
            rectangle(frame.width, frame.height),
            (frame.width, frame.height),
            "other",
        )
    });
    let path = place(&natural, size, &frame, flip, degrees);
    let shadow = crate::iwa_shadow::shadow(store, shape.message(2).and_then(|r| r.varint(1)));
    // Reflection: properties field 5 (an empty message is none).
    let reflection = props
        .iter()
        .find_map(|p| p.message(5))
        .and_then(|r| crate::iwa_object_info::from_message(&r));
    Some(Shape {
        frame,
        path,
        fill,
        stroke,
        opacity,
        shadow,
        reflection,
        info: crate::iwa_object_info::info(shape.message(1).as_ref()),
        kind,
    })
}
