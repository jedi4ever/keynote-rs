//! Transitions and builds of Keynote 6+ slides (facts: `docs/format/keynote-iwa.md`,
//! "Transitions and builds").

use iwork_core::protobuf::{Message, WireValue};
use iwork_core::ObjectStore;

use crate::animation::{self, Build, BuildKind, Delivery, Effect, Transition};
use crate::iwa_slide_parts::{reference, references};
use crate::Layer;

const SLIDE_TRANSITION_FIELD: u32 = 4;
const SLIDE_BUILD_CHUNKS_FIELD: u32 = 43;
const BUILD_TYPE: u32 = 8;
const BUILD_CHUNK_TYPE: u32 = 153;

/// The last fixed64 value of field `number`, as a double.
fn double(message: &Message<'_>, number: u32) -> Option<f64> {
    message
        .fields()
        .iter()
        .rev()
        .find(|f| f.number == number)
        .and_then(|f| match f.value {
            WireValue::Fixed64(v) => Some(f64::from_bits(v)),
            _ => None,
        })
}

fn payload(store: &ObjectStore, id: u64, type_id: u32) -> Option<Message<'_>> {
    let object = store.get(id)?;
    (object.type_id() == Some(type_id)).then(|| object.message(0))?
}

/// Slide field 4 -> 2 -> 8: `{2: kind, 3: duration, 5: delay}`; kind `none` is none.
pub(crate) fn transition(slide: &Message<'_>) -> Option<Transition> {
    let attributes = slide.message(SLIDE_TRANSITION_FIELD)?.message(2)?.message(8)?;
    let mut transition = animation::transition(attributes.string(2)?)?;
    transition.duration = double(&attributes, 3);
    transition.delay = double(&attributes, 5);
    Some(transition)
}

/// The builds in play order: slide field 43 lists the build chunks (153), each naming its
/// build (8). `drawn` maps a slide drawable to the part of `order` it became; a build of a
/// drawable not on the slide is left out.
pub(crate) fn builds(
    store: &ObjectStore,
    slide: &Message<'_>,
    order: &[Layer],
    drawn: &[(u64, std::ops::Range<usize>)],
) -> Vec<Build> {
    references(slide, SLIDE_BUILD_CHUNKS_FIELD)
        .into_iter()
        .filter_map(|id| {
            let chunk = payload(store, id, BUILD_CHUNK_TYPE)?;
            read(store, &chunk, order, drawn)
        })
        .collect()
}

/// Chunk: 1 build, 3 delay, 4 duration, 5 automatic, 6 referent (1 after, 0 with). Build:
/// 1 drawable, 2 delivery name, 4 -> 18 `{1: In / Out / Action, 2: effect, 3: duration,
/// 5: delay}`.
fn read(
    store: &ObjectStore,
    chunk: &Message<'_>,
    order: &[Layer],
    drawn: &[(u64, std::ops::Range<usize>)],
) -> Option<Build> {
    let build = payload(store, reference(chunk, 1)?, BUILD_TYPE)?;
    let drawable = reference(&build, 1)?;
    let range = drawn.iter().find(|(id, _)| *id == drawable)?.1.clone();
    let targets: Vec<Layer> = order.get(range)?.to_vec();
    if targets.is_empty() {
        return None;
    }
    let style = build.message(4)?.message(18)?;
    let kind = match style.string(1)? {
        "In" => BuildKind::In,
        "Out" => BuildKind::Out,
        "Action" => BuildKind::Action,
        _ => return None,
    };
    let effect_name = style.string(2)?.to_owned();
    let trigger = animation::trigger(chunk.varint(5)? != 0, chunk.varint(6) != Some(0));
    Some(Build {
        targets,
        kind,
        effect: Effect::of(&effect_name),
        effect_name,
        delivery: Delivery::from_name(build.string(2)?),
        duration: double(chunk, 4).or_else(|| double(&style, 3)),
        delay: double(chunk, 3).or_else(|| double(&style, 5)).unwrap_or(0.0),
        trigger,
    })
}
