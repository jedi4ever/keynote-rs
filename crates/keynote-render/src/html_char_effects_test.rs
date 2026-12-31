//! The CSS of character effects (ADR 0038).

use keynote::{Capitals, CharStyle, Color, Script, Shadow, ShadowKind, TextEffects, TextLine};

use crate::html_char_effects::{effects_css, lang_attribute};

fn css(effects: TextEffects) -> String {
    effects_css(&CharStyle {
        size: Some(30.0),
        effects,
        ..CharStyle::default()
    })
}

#[test]
fn tracking_is_letter_spacing_in_ems() {
    let tight = TextEffects {
        tracking: Some(-0.01),
        ..TextEffects::default()
    };
    assert_eq!(css(tight), "letter-spacing:-0.0100em;");
    let none = TextEffects {
        tracking: Some(0.0),
        ..TextEffects::default()
    };
    assert_eq!(css(none), "");
}

#[test]
fn lines_outline_and_capitals() {
    let effects = TextEffects {
        underline: Some(TextLine::Double),
        strikethrough: Some(TextLine::Single),
        outline: Some(true),
        capitals: Some(Capitals::SmallCaps),
        ..TextEffects::default()
    };
    let out = css(effects);
    assert!(
        out.contains("text-decoration-line:underline line-through;"),
        "{out}"
    );
    assert!(out.contains("text-decoration-style:double;"), "{out}");
    assert!(out.contains("-webkit-text-fill-color:transparent;"), "{out}");
    assert!(out.contains("font-variant-caps:small-caps;"), "{out}");
    let cleared = TextEffects {
        underline: Some(TextLine::None),
        capitals: Some(Capitals::Normal),
        ..TextEffects::default()
    };
    assert_eq!(css(cleared), "");
    let title = TextEffects {
        capitals: Some(Capitals::TitleCaps),
        ..TextEffects::default()
    };
    assert_eq!(css(title), "text-transform:capitalize;");
}

#[test]
fn superscript_is_smaller_and_raised_and_a_shift_moves_the_baseline() {
    let up = TextEffects {
        script: Some(Script::Superscript),
        baseline_shift: Some(4.0),
        ..TextEffects::default()
    };
    assert_eq!(
        css(up),
        "vertical-align:super;font-size:calc(var(--k,1)*20.00px);"
    );
    let shifted = TextEffects {
        script: Some(Script::Normal),
        baseline_shift: Some(-2.5),
        ..TextEffects::default()
    };
    assert_eq!(css(shifted), "vertical-align:calc(var(--k,1)*-2.50px);");
}

#[test]
fn shadow_highlight_and_language() {
    let black = Color::new(0.0, 0.0, 0.0, 0.5);
    let effects = TextEffects {
        shadow: Some(Shadow {
            color: black,
            dx: 1.0,
            dy: 2.0,
            blur: 3.0,
            kind: ShadowKind::Drop,
        }),
        highlight: Some(Color::new(1.0, 1.0, 0.0, 1.0)),
        language: Some("en_US".to_owned()),
        ..TextEffects::default()
    };
    let style = CharStyle {
        effects,
        ..CharStyle::default()
    };
    let out = effects_css(&style);
    assert!(
        out.contains("text-shadow:calc(var(--k,1)*1.00px) calc(var(--k,1)*2.00px)"),
        "{out}"
    );
    assert!(out.contains("background-color:rgba(255,255,0,1);"), "{out}");
    assert_eq!(lang_attribute(&style), " lang=\"en-US\"");
}

#[test]
fn ligatures_off_and_all() {
    let off = TextEffects {
        ligatures: Some(keynote::Ligatures::None),
        ..TextEffects::default()
    };
    assert_eq!(css(off), "font-variant-ligatures:none;");
    let all = TextEffects {
        ligatures: Some(keynote::Ligatures::All),
        ..TextEffects::default()
    };
    assert_eq!(
        css(all),
        "font-variant-ligatures:common-ligatures discretionary-ligatures;"
    );
    let default = TextEffects {
        ligatures: Some(keynote::Ligatures::Default),
        ..TextEffects::default()
    };
    assert_eq!(css(default), "");
}
