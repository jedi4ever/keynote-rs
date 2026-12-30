//! Slide transitions and builds of Keynote 6+ decks (facts: `docs/format/keynote-iwa.md`,
//! "Transitions and builds").

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, BuildKind, Delivery, Effect, Layer, Trigger};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn double(w: &mut ProtoWriter, field: u32, value: f64) -> &mut ProtoWriter {
    w.fixed64(field, value.to_bits())
}

/// Slide field 4: `{2: {8: {1: "Transition", 2: kind, 3: duration, 5: delay}}}`.
fn transition(kind: &str) -> ProtoWriter {
    let mut attributes = ProtoWriter::new();
    attributes.string(1, "Transition").string(2, kind);
    double(&mut attributes, 3, 1.5);
    double(&mut attributes, 5, 0.0);
    let mut inner = ProtoWriter::new();
    inner.message(8, &attributes);
    let mut outer = ProtoWriter::new();
    outer.message(2, &inner);
    outer
}

/// Build (8): 1 drawable, 2 delivery, 4 -> 18 `{1: kind, 2: effect, 3: duration}`.
fn build(drawable: u64, kind: &str, effect: &str) -> ProtoWriter {
    let mut style = ProtoWriter::new();
    style.string(1, kind).string(2, effect);
    double(&mut style, 3, 0.5);
    let mut attributes = ProtoWriter::new();
    attributes.message(18, &style);
    let mut b = ProtoWriter::new();
    b.message(1, &reference(drawable))
        .string(2, "All at Once")
        .message(4, &attributes);
    b
}

/// Build chunk (153): 1 build, 3 delay, 4 duration, 5 automatic, 6 after (1) / with (0).
fn chunk(build: u64, delay: f64, automatic: u64, after: u64) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.message(1, &reference(build));
    double(&mut c, 3, delay);
    double(&mut c, 4, 0.75);
    c.varint(5, automatic).varint(6, after);
    c
}

/// One slide with two movies (20, 21) and three builds; the action build aims at `pulse`.
fn deck(kind: &str, pulse: u64) -> keynote::Presentation {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(
        2,
        2,
        ProtoWriter::new().message(3, ProtoWriter::new().message(2, &reference(3))),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    let mut slide = ProtoWriter::new();
    slide
        .message(4, &transition(kind))
        .message(7, &reference(20))
        .message(7, &reference(21));
    for id in [30, 31, 32] {
        slide.message(2, &reference(id));
    }
    for id in [40, 41, 42] {
        slide.message(43, &reference(id));
    }
    add(10, 5, &slide);
    add(20, 3007, ProtoWriter::new().varint(24, 0));
    add(21, 3007, ProtoWriter::new().varint(24, 0));
    add(30, 8, &build(21, "In", "apple:dissolve"));
    add(31, 8, &build(20, "Out", "apple:bc-appear"));
    add(32, 8, &build(pulse, "Action", "apple:action-pulse"));
    add(40, 153, &chunk(30, 0.0, 0, 1));
    add(41, 153, &chunk(31, 4.0, 1, 1));
    add(42, 153, &chunk(32, 0.0, 1, 0));
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

#[test]
fn slide_transition_is_slide_field_4_and_none_is_no_transition() {
    let pushed = deck("apple:push", 20);
    let transition = pushed.slides()[0].transition.clone().unwrap();
    assert_eq!(
        (
            transition.kind.as_str(),
            transition.effect,
            transition.duration,
            transition.delay
        ),
        ("apple:push", Effect::Push, Some(1.5), Some(0.0))
    );
    assert_eq!((transition.direction, transition.automatic), (None, false));
    assert_eq!(deck("none", 20).slides()[0].transition, None);
}

#[test]
fn builds_follow_the_chunk_list_and_target_their_drawable() {
    let deck = deck("none", 99);
    let builds = &deck.slides()[0].builds;
    // The third build names a drawable that is not on the slide: left out.
    assert_eq!(builds.len(), 2);
    let first = &builds[0];
    assert_eq!(first.targets, vec![Layer::Media(1)]);
    assert_eq!(
        (first.kind, first.effect, first.effect_name.as_str()),
        (BuildKind::In, Effect::Dissolve, "apple:dissolve")
    );
    assert_eq!(first.delivery, Delivery::AllAtOnce);
    assert_eq!(
        (first.duration, first.delay, first.trigger),
        (Some(0.75), 0.0, Trigger::OnClick)
    );
    let second = &builds[1];
    assert_eq!(second.targets, vec![Layer::Media(0)]);
    assert_eq!(
        (second.kind, second.effect, second.delay, second.trigger),
        (BuildKind::Out, Effect::Appear, 4.0, Trigger::AfterPrevious)
    );
}

#[test]
fn an_automatic_chunk_with_referent_0_runs_with_the_previous_build() {
    let deck = deck("none", 20);
    let builds = &deck.slides()[0].builds;
    assert_eq!(
        (builds[2].kind, builds[2].effect, builds[2].trigger),
        (BuildKind::Action, Effect::Emphasis, Trigger::WithPrevious)
    );
}
