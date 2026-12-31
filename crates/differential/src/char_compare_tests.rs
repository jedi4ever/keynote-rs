//! Character effect keys match libetonyek's printing (ADR 0038).

use keynote::{Capitals, CharStyle, Color, Script, TextEffects, TextLine};

use super::key;

fn style(size: f64, effects: TextEffects) -> CharStyle {
    CharStyle {
        size: Some(size),
        effects,
        ..CharStyle::default()
    }
}

#[test]
fn keys_follow_libetonyeks_attribute_values() {
    let effects = TextEffects {
        tracking: Some(-0.01),
        underline: Some(TextLine::Single),
        strikethrough: Some(TextLine::None),
        capitals: Some(Capitals::TitleCaps),
        language: Some("en_US".into()),
        ..TextEffects::default()
    };
    assert_eq!(
        key(&style(32.0, effects)),
        "fo:letter-spacing=99.0000%; style:text-underline-type=single; \
         fo:text-transform=capitalize; fo:language=en"
    );
}

#[test]
fn a_baseline_shift_is_a_share_of_the_size_and_superscript_wins() {
    let raised = TextEffects {
        baseline_shift: Some(1.0),
        script: Some(Script::Normal),
        ..TextEffects::default()
    };
    assert_eq!(key(&style(32.0, raised)), "style:text-position=3.12% 100%");
    let both = TextEffects {
        baseline_shift: Some(1.0),
        script: Some(Script::Subscript),
        outline: Some(true),
        capitals: Some(Capitals::SmallCaps),
        highlight: Some(Color::new(0.968_627_5, 0.968_627_4, 0.968_627_4, 1.0)),
        ..TextEffects::default()
    };
    assert_eq!(
        key(&style(32.0, both)),
        "style:text-outline=true; style:text-position=sub; fo:font-variant=small-caps; \
         fo:background-color=#f7f7f7"
    );
}
