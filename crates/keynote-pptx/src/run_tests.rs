use keynote::{Capitals, CharStyle, Color, ColorSpace, Script, TextEffects, TextLine};
use pptx_writer::{Caps, Strike, Underline};

use super::run;
use crate::context::testing::with_context;
use crate::Loss;

fn keynote_run(text: &str, style: CharStyle) -> keynote::Run {
    keynote::Run {
        text: text.to_owned(),
        style,
        link: None,
        picture: None,
    }
}

#[test]
fn a_run_keeps_font_size_colour_and_face() {
    let style = CharStyle {
        font: Some("HelveticaNeue-LightItalic".into()),
        size: Some(36.0),
        bold: Some(true),
        color: Some(Color {
            red: 1.0,
            green: 0.0,
            blue: 0.0,
            alpha: 1.0,
            space: ColorSpace::Srgb,
        }),
        ..CharStyle::default()
    };
    let r = with_context(|cx| run(&keynote_run("Hi", style), 24.0, 0.5, cx));
    assert_eq!(r.font.as_deref(), Some("Helvetica Neue Light"));
    assert_eq!((r.size, r.bold, r.italic), (Some(36.0), true, true));
    let c = r.color.unwrap();
    assert_eq!(
        (c.red, format!("{:.1}", c.alpha)),
        (255, "0.5".into()),
        "the box's opacity fades the text"
    );
    let plain = with_context(|cx| run(&keynote_run("x", CharStyle::default()), 24.0, 1.0, cx));
    assert_eq!(
        (plain.size, plain.font, plain.color.unwrap().red),
        (Some(24.0), None, 0)
    );
}

#[test]
fn character_effects_carry_over() {
    let effects = TextEffects {
        underline: Some(TextLine::Single),
        strikethrough: Some(TextLine::Double),
        capitals: Some(Capitals::SmallCaps),
        tracking: Some(-0.05),
        script: Some(Script::Superscript),
        language: Some("en_GB".into()),
        ..TextEffects::default()
    };
    let style = CharStyle {
        size: Some(20.0),
        effects,
        ..CharStyle::default()
    };
    let mut source = keynote_run("x", style);
    source.link = Some("https://example.com/".into());
    let r = with_context(|cx| run(&source, 24.0, 1.0, cx));
    assert_eq!(
        (r.underline, r.strike, r.caps),
        (Underline::Single, Strike::Double, Caps::Small)
    );
    assert_eq!(format!("{:.1}", r.letter_spacing.unwrap()), "-1.0");
    assert_eq!(r.baseline, Some(0.3));
    assert_eq!(r.lang.as_deref(), Some("en-GB"));
    assert_eq!(r.link.as_deref(), Some("https://example.com/"));
    let none = TextEffects {
        underline: Some(TextLine::None),
        ..TextEffects::default()
    };
    let r = with_context(|cx| {
        run(
            &keynote_run(
                "x",
                CharStyle {
                    effects: none,
                    ..CharStyle::default()
                },
            ),
            24.0,
            1.0,
            cx,
        )
    });
    assert_eq!(
        r.underline,
        Underline::None,
        "a stored 'no underline' is no underline"
    );
}

#[test]
fn title_case_changes_the_text_and_hollow_or_shadowed_text_is_counted() {
    let effects = TextEffects {
        capitals: Some(Capitals::TitleCaps),
        outline: Some(true),
        ..TextEffects::default()
    };
    let (r, left) = with_context(|cx| {
        let r = run(
            &keynote_run(
                "the quick fox",
                CharStyle {
                    effects,
                    ..CharStyle::default()
                },
            ),
            24.0,
            1.0,
            cx,
        );
        (r, cx.left_out.clone())
    });
    assert_eq!(r.text, "The Quick Fox");
    assert_eq!(left.count(Loss::OutlinedText), 1);
}

/// A picture inside a line of text is not written (level 1): it is counted.
#[test]
fn a_picture_inside_text_is_counted_as_not_carried_over() {
    let mut r = keynote_run("", CharStyle::default());
    r.picture = Some(Box::new(keynote::Media {
        kind: keynote::MediaKind::Image,
        frame: None,
        entry: Some("pic.png".into()),
        poster: None,
        crop: None,
        playback: None,
        opacity: None,
        shadow: None,
        cutout: None,
        source: None,
        reflection: None,
        info: keynote::ObjectInfo::default(),
        flip: (false, false),
        rotation: 0.0,
        baseline: None,
        mask_turn: 0.0,
    }));
    let counted = with_context(|cx| {
        let _ = run(&r, 12.0, 1.0, cx);
        cx.left_out.count(Loss::InlinePicture)
    });
    assert_eq!(counted, 1);
}
