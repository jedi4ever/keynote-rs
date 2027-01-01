use keynote::{Alignment, CharStyle, LineSpacingMode, ListLabel};
use pptx_writer::{Align, Spacing};

use super::paragraphs;
use crate::context::testing::with_context;

fn para(text: &str, size: f64) -> keynote::Paragraph {
    let style = CharStyle {
        size: Some(size),
        ..CharStyle::default()
    };
    keynote::Paragraph {
        runs: vec![keynote::Run {
            text: text.into(),
            style,
            link: None,
            picture: None,
        }],
        ..keynote::Paragraph::default()
    }
}

#[test]
fn alignment_line_spacing_and_indents_carry_over() {
    let centred = keynote::Paragraph {
        alignment: Some(Alignment::Center),
        line_spacing: Some(2.0),
        ..para("a", 20.0)
    };
    let exact = keynote::Paragraph {
        line_spacing: Some(30.0),
        line_spacing_mode: LineSpacingMode::Exactly,
        left_indent: Some(36.0),
        first_line_indent: Some(10.0),
        ..para("b", 20.0)
    };
    let ps = with_context(|cx| paragraphs(&[centred, exact], 24.0, 1.0, cx));
    assert_eq!(
        (ps[0].align, ps[0].line_spacing),
        (Align::Center, Some(Spacing::Percent(2.0)))
    );
    assert_eq!(ps[1].line_spacing, Some(Spacing::Points(30.0)));
    assert_eq!(
        (ps[1].margin_left.get(), ps[1].indent.get()),
        (36 * 12_700, -26 * 12_700)
    );
}

#[test]
fn spacing_between_paragraphs_is_the_larger_of_after_and_before() {
    let one = keynote::Paragraph {
        space_before: Some(50.0),
        space_after: Some(10.0),
        ..para("a", 20.0)
    };
    let two = keynote::Paragraph {
        space_before: Some(24.0),
        space_after: Some(30.0),
        ..para("b", 20.0)
    };
    let three = keynote::Paragraph {
        space_before: Some(6.0),
        space_after: Some(99.0),
        ..para("c", 20.0)
    };
    let ps = with_context(|cx| paragraphs(&[one, two, three], 24.0, 1.0, cx));
    assert_eq!(ps[0].space_before, None, "none above the first");
    assert_eq!(ps[0].space_after, Some(Spacing::Points(10.0)));
    assert_eq!(
        ps[1].space_before,
        Some(Spacing::Points(14.0)),
        "10 after + 14 = the larger 24"
    );
    assert_eq!(ps[2].space_before, None, "6 is less than the 30 already there");
    assert_eq!(ps[2].space_after, None, "none below the last");
}

#[test]
fn a_bullet_hangs_at_its_indent_and_the_text_starts_after_the_label_width() {
    let item = keynote::Paragraph {
        label: Some(ListLabel::Bullet("\u{2022}".into())),
        label_indent: Some(10.0),
        label_width: Some(1.5),
        label_scale: Some(0.8),
        label_font: Some("Menlo-Regular".into()),
        level: 1,
        ..para("item", 20.0)
    };
    let p = &with_context(|cx| paragraphs(&[item], 24.0, 1.0, cx))[0];
    assert_eq!((p.margin_left.get(), p.indent.get()), (40 * 12_700, -30 * 12_700));
    let b = p.bullet.as_ref().unwrap();
    assert_eq!(
        (b.character.as_str(), b.size, b.font.as_deref()),
        ("\u{2022}", Some(0.8), Some("Menlo"))
    );
    assert_eq!(p.level, 1);
}

#[test]
fn a_number_is_text_with_a_tab_to_where_the_text_starts() {
    let item = keynote::Paragraph {
        label: Some(ListLabel::Number("3.".into())),
        label_indent: Some(0.0),
        text_indent: Some(30.0),
        ..para("third", 20.0)
    };
    let p = &with_context(|cx| paragraphs(&[item], 24.0, 1.0, cx))[0];
    assert_eq!(p.runs[0].text, "3.\t");
    assert_eq!(p.runs[0].size, Some(20.0));
    assert_eq!(p.tabs[0].position.get(), 30 * 12_700);
    assert!(p.bullet.is_none());
}

#[test]
fn empty_paragraphs_before_one_become_empty_lines_of_its_size() {
    let after_blank = keynote::Paragraph {
        blank_before: 2,
        ..para("x", 30.0)
    };
    let ps = with_context(|cx| paragraphs(&[after_blank], 24.0, 1.0, cx));
    assert_eq!(ps.len(), 3);
    assert_eq!(ps[0].runs.len(), 0);
    assert_eq!(ps[0].end_size, Some(30.0));
}
