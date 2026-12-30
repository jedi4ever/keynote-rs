//! Slide transitions and builds of Keynote 2-5 decks (facts: `docs/format/apxl-animation.md`).

use iwork_testkit::zip_package;
use keynote::{open_bytes, BuildKind, Delivery, Effect, Layer, Trigger};

/// A deck of one slide: `style` goes in the slide's slide style, `page` in its drawables,
/// `events` in `key:events`, `chunks` in `key:build-chunks`.
fn deck(style: &str, page: &str, events: &str, chunks: &str) -> keynote::Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:stylesheet><sf:styles><sf:slide-style sf:ident="slideStyleID">
      <sf:property-map>{style}</sf:property-map></sf:slide-style></sf:styles></key:stylesheet>
      <key:page><sf:layers><sf:layer><sf:drawables>{page}</sf:drawables></sf:layer></sf:layers></key:page>
      <key:events>{events}</key:events><key:build-chunks>{chunks}</key:build-chunks>
      </key:slide></key:slide-list></key:presentation>"#
    );
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap()
}

fn number(name: &str, value: &str) -> String {
    format!("<key:{name}><key:number sfa:number=\"{value}\" sfa:type=\"f\"/></key:{name}>")
}

const TEXT_BOX: &str = r#"<sf:shape sfa:ID="SFDShapeInfo-1"><sf:geometry><sf:size sfa:w="200" sfa:h="50"/>
  <sf:position sfa:x="10" sfa:y="20"/></sf:geometry><sf:text><sf:text-storage><sf:text-body>
  <sf:p>Hello</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>"#;

#[test]
fn keynote_4_transition_is_read_from_the_slide_style() {
    let style = format!(
        r#"<sf:transition><sf:transition-attributes key:type="apple:push">{}{}{}{}</sf:transition-attributes></sf:transition>"#,
        number("direction", "11"),
        number("animationAuto", "1"),
        r#"<key:animationDelay><key:decimal-number sfa:number="1.5" sfa:type="d"/></key:animationDelay>"#,
        number("animationDuration", "2"),
    );
    let deck = deck(&style, "", "", "");
    let transition = deck.slides()[0].transition.clone().unwrap();
    assert_eq!(transition.kind, "apple:push");
    assert_eq!(transition.effect, Effect::Push);
    assert_eq!(transition.direction, Some(11));
    assert_eq!(transition.duration, Some(2.0));
    assert_eq!(transition.delay, Some(1.5));
    assert!(transition.automatic);
}

#[test]
fn transition_duration_can_sit_beside_the_attributes_and_none_is_no_transition() {
    let style = r#"<sf:transition><sf:transition-attributes key:type="com.apple.iWork.Keynote.BLTFadeThruColor"/></sf:transition>
      <sf:animationDuration><sf:decimal-number sfa:number="1" sfa:type="d"/></sf:animationDuration>"#;
    let transition = deck(style, "", "", "").slides()[0].transition.clone().unwrap();
    assert_eq!(
        (transition.effect, transition.duration, transition.automatic),
        (Effect::Dissolve, Some(1.0), false)
    );
    let none = r#"<sf:transition><sf:transition-attributes key:type="none"/></sf:transition>"#;
    assert_eq!(deck(none, "", "", "").slides()[0].transition, None);
}

fn build(effect: &str, kind: &str, auto: &str, referent: &str) -> String {
    format!(
        r#"<key:build sfa:ID="BGBuild-{kind}" key:chunking="0" key:duration="0.5"><key:info-ref sfa:IDREF="SFDShapeInfo-1"/>
        <key:style key:type="{effect}">{}{}{}{}</key:style></key:build>"#,
        number("animationType", kind),
        number("animationAuto", auto),
        number("animationTimingReferent", referent),
        number("animationDelay", "0.25"),
    )
}

#[test]
fn keynote_2_3_builds_follow_the_event_list() {
    let events = build("apple:dissolve", "1", "0", "1") + &build("apple:appear", "2", "1", "0");
    let deck = deck("", TEXT_BOX, &events, "");
    let builds = &deck.slides()[0].builds;
    assert_eq!(builds.len(), 2);
    let first = &builds[0];
    assert_eq!(first.targets, vec![Layer::Text(0)]);
    assert_eq!(first.kind, BuildKind::In);
    assert_eq!(first.effect_name, "apple:dissolve");
    assert_eq!(first.effect, Effect::Dissolve);
    assert_eq!(first.delivery, Delivery::AllAtOnce);
    assert_eq!((first.duration, first.delay), (Some(0.5), 0.25));
    assert_eq!(first.trigger, Trigger::OnClick);
    assert_eq!(
        (builds[1].kind, builds[1].effect, builds[1].trigger),
        (BuildKind::Out, Effect::Appear, Trigger::WithPrevious)
    );
}

#[test]
fn keynote_4_5_build_chunks_set_the_order_and_may_override_the_timing() {
    let events = build("apple:dissolve", "1", "0", "1")
        + &build("apple:wipe", "1", "0", "1").replace("BGBuild-1", "BGBuild-2");
    let chunks = r#"<key:build-chunk key:duration="-1" key:delay="-1" key:auto-defers-to-parent="true" key:referent-defers-to-parent="true"><key:parent-build-ref sfa:IDREF="BGBuild-2"/></key:build-chunk>
      <key:build-chunk key:duration="1.25" key:delay="2" key:auto-defers-to-parent="true" key:referent-defers-to-parent="true"><key:parent-build-ref sfa:IDREF="BGBuild-1"/></key:build-chunk>"#;
    let deck = deck("", TEXT_BOX, &events, chunks);
    let builds = &deck.slides()[0].builds;
    let got: Vec<_> = builds
        .iter()
        .map(|b| (b.effect, b.trigger, b.duration, b.delay))
        .collect();
    assert_eq!(
        got,
        vec![
            (Effect::Wipe, Trigger::OnClick, Some(0.5), 0.25),
            (Effect::Dissolve, Trigger::OnClick, Some(1.25), 2.0),
        ]
    );
}

#[test]
fn a_build_of_an_object_that_is_not_on_the_slide_is_left_out() {
    let events = build("apple:dissolve", "1", "0", "1").replace("SFDShapeInfo-1", "missing");
    assert_eq!(deck("", TEXT_BOX, &events, "").slides()[0].builds, vec![]);
}

#[test]
fn effect_names_map_to_families() {
    let cases = [
        ("apple:appear", Effect::Appear),
        ("apple:bc-appear", Effect::Appear),
        ("apple:dissolve", Effect::Dissolve),
        ("apple:movein", Effect::MoveIn),
        ("apple:push", Effect::Push),
        ("apple:wipe-iris", Effect::Wipe),
        ("apple:scale", Effect::Scale),
        ("apple:movie-start", Effect::MediaStart),
        ("apple:web-video-start", Effect::MediaStart),
        ("apple:action-pulse", Effect::Emphasis),
        ("apple:3D-cube", Effect::Other),
    ];
    for (name, family) in cases {
        assert_eq!(Effect::of(name), family, "{name}");
    }
}
