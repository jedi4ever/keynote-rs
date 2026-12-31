//! Keynote 2-5 text delivery (by bullet, by bullet group), chunk positions, the timing of
//! later chunks and decoded directions (facts: `docs/format/apxl-animation.md`).

use iwork_testkit::zip_package;
use keynote::{open_bytes, Chunk, Delivery, Direction, Effect, Trigger};

fn deck(style: &str, events: &str, chunks: &str) -> keynote::Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">
      <key:slide-list><key:slide><key:stylesheet><sf:styles><sf:slide-style sf:ident="slideStyleID">
      <sf:property-map>{style}</sf:property-map></sf:slide-style></sf:styles></key:stylesheet>
      <key:page><sf:layers><sf:layer><sf:drawables>{TEXT_BOX}</sf:drawables></sf:layer></sf:layers></key:page>
      <key:events>{events}</key:events><key:build-chunks>{chunks}</key:build-chunks>
      </key:slide></key:slide-list></key:presentation>"#
    );
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap()
}

const TEXT_BOX: &str = r#"<sf:shape sfa:ID="SFDShapeInfo-1"><sf:geometry><sf:size sfa:w="200" sfa:h="50"/>
  <sf:position sfa:x="10" sfa:y="20"/></sf:geometry><sf:text><sf:text-storage><sf:text-body>
  <sf:p>One</sf:p><sf:p sf:list-level="2">Two</sf:p></sf:text-body></sf:text-storage></sf:text></sf:shape>"#;

fn number(name: &str, value: &str) -> String {
    format!("<key:{name}><key:number sfa:number=\"{value}\" sfa:type=\"f\"/></key:{name}>")
}

/// A build-in of the text box: `chunking` as stored, `extra` style properties.
fn build(effect: &str, chunking: &str, extra: &str) -> String {
    format!(
        r#"<key:build sfa:ID="BGBuild-1" key:chunking="{chunking}" key:duration="0.5"><key:info-ref sfa:IDREF="SFDShapeInfo-1"/>
        <key:style key:type="{effect}">{}{}{extra}</key:style></key:build>"#,
        number("animationType", "1"),
        number("animationAuto", "0"),
    )
}

fn transition(kind: &str, direction: &str) -> String {
    format!(
        r#"<sf:transition><sf:transition-attributes key:type="{kind}">{}</sf:transition-attributes></sf:transition>"#,
        number("direction", direction)
    )
}

#[test]
fn chunking_1_is_by_bullet_2_by_bullet_group_and_others_are_kept() {
    let delivery = |chunking: &str| {
        let deck = deck("", &build("apple:dissolve", chunking, ""), "");
        deck.slides()[0].builds[0].delivery.clone()
    };
    assert_eq!(delivery("1"), Delivery::ByBullet);
    assert_eq!(delivery("2"), Delivery::ByBulletGroup);
    assert_eq!(delivery("0"), Delivery::AllAtOnce);
    assert_eq!(delivery("7"), Delivery::Other("7".to_owned()));
}

#[test]
fn keynote_2_3_later_chunks_follow_the_interchunk_properties() {
    let extra = number("animationInterchunkAuto", "1") + &number("animationInterchunkDelay", "0.75");
    let deck = deck("", &build("apple:dissolve", "1", &extra), "");
    let build = &deck.slides()[0].builds[0];
    assert_eq!((build.chunk, build.interchunk), (None, Some(0.75)));
    let manual = deck_without_auto();
    assert_eq!(manual.slides()[0].builds[0].interchunk, None);
}

fn deck_without_auto() -> keynote::Presentation {
    deck(
        "",
        &build("apple:dissolve", "1", &number("animationInterchunkAuto", "0")),
        "",
    )
}

#[test]
fn keynote_4_5_chunks_of_one_build_are_numbered_and_later_ones_take_the_interchunk_timing() {
    let extra = number("animationInterchunkAuto", "1") + &number("animationInterchunkDelay", "0.25");
    let chunk = r#"<key:build-chunk key:duration="-1" key:delay="-1" key:auto-defers-to-parent="true" key:referent-defers-to-parent="true"><key:parent-build-ref sfa:IDREF="BGBuild-1"/></key:build-chunk>"#;
    let deck = deck("", &build("apple:dissolve", "1", &extra), &chunk.repeat(3));
    let builds = &deck.slides()[0].builds;
    let got: Vec<_> = builds.iter().map(|b| (b.chunk, b.trigger, b.delay)).collect();
    let at = |index| Some(Chunk { index, count: 3 });
    assert_eq!(
        got,
        vec![
            (at(0), Trigger::OnClick, 0.0),
            (at(1), Trigger::AfterPrevious, 0.25),
            (at(2), Trigger::AfterPrevious, 0.25),
        ]
    );
}

#[test]
fn transition_directions_decode_per_effect() {
    let heading = |kind: &str, code: &str| {
        let deck = deck(&transition(kind, code), "", "");
        deck.slides()[0].transition.clone().unwrap().heading
    };
    assert_eq!(heading("apple:push", "10"), Some(Direction::LeftToRight));
    assert_eq!(heading("apple:push", "11"), Some(Direction::RightToLeft));
    assert_eq!(
        heading("apple:slide", "16"),
        Some(Direction::BottomLeftToTopRight)
    );
    assert_eq!(heading("apple:reveal", "12"), Some(Direction::TopToBottom));
    assert_eq!(heading("apple:revolve", "13"), Some(Direction::BottomToTop));
    assert_eq!(heading("apple:3D-cube", "10"), Some(Direction::LeftToRight));
    assert_eq!(
        heading("com.apple.iWork.Keynote.BLTMosaicFlip", "12"),
        Some(Direction::TopToBottom)
    );
    assert_eq!(heading("apple:wipe", "23"), Some(Direction::BottomToTop));
    assert_eq!(heading("apple:scale", "33"), Some(Direction::ScaleIn));
    // Codes not in the family's table, and families without directions, stay undecoded.
    assert_eq!(heading("apple:3D-cube", "14"), None);
    assert_eq!(heading("apple:wipe-iris", "173"), None);
    assert_eq!(heading("apple:dissolve", "11"), None);
    assert_eq!(heading("apple:push", "99"), None);
}

#[test]
fn build_directions_share_the_transition_tables() {
    let heading = |effect: &str, code: &str| {
        let deck = deck("", &build(effect, "0", &number("direction", code)), "");
        let build = deck.slides()[0].builds[0].clone();
        (build.direction, build.heading)
    };
    assert_eq!(
        heading("apple:movein", "10"),
        (Some(10), Some(Direction::LeftToRight))
    );
    assert_eq!(
        heading("apple:move in", "13"),
        (Some(13), Some(Direction::BottomToTop))
    );
    assert_eq!(
        heading("apple:wipe", "22"),
        (Some(22), Some(Direction::TopToBottom))
    );
    assert_eq!(
        heading("apple:push", "11"),
        (Some(11), Some(Direction::RightToLeft))
    );
    assert_eq!(heading("apple:movein", "3"), (Some(3), None));
    assert_eq!(heading("apple:appear", "1"), (Some(1), None));
}

#[test]
fn more_effect_names_have_families() {
    let cases = [
        ("apple:slide", Effect::MoveIn),
        ("apple:move in", Effect::MoveIn),
        ("apple:3D-cube", Effect::Cube),
        ("apple:revolve", Effect::Flip),
        ("apple:pageflip", Effect::Flip),
        ("com.apple.iWork.Keynote.BLTMosaicFlip", Effect::Flip),
        ("apple:wipe-iris", Effect::Iris),
        ("apple:spin", Effect::Spin),
        ("apple:twirl", Effect::Spin),
        ("apple:doorway", Effect::Other),
    ];
    for (name, family) in cases {
        assert_eq!(Effect::of(name), family, "{name}");
    }
}
