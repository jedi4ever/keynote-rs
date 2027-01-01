//! Paragraph layout on the page: indents, line spacing modes, tabs (ADR 0039).

use keynote::{CharStyle, LineSpacingMode, Paragraph, Run, TabAlignment, TabStop};

fn html(paragraph: &Paragraph) -> String {
    let mut out = String::new();
    crate::html_paragraph::paragraph_html(paragraph, &mut out);
    out
}

fn text(text: &str) -> Vec<Run> {
    vec![Run {
        text: text.to_owned(),
        style: CharStyle::default(),
        link: None,
        picture: None,
    }]
}

#[test]
fn indents_pad_the_paragraph_and_move_the_first_line() {
    let paragraph = Paragraph {
        runs: text("quote"),
        first_line_indent: Some(13.3),
        left_indent: Some(50.3),
        right_indent: Some(8.0),
        ..Paragraph::default()
    };
    let out = html(&paragraph);
    assert!(out.contains("padding-left:50.3px;"), "{out}");
    assert!(out.contains("text-indent:-37.0px;"), "{out}");
    assert!(out.contains("padding-right:8.0px;"), "{out}");
}

#[test]
fn equal_first_and_left_indents_move_no_line_on_their_own() {
    let paragraph = Paragraph {
        runs: text("a"),
        first_line_indent: Some(15.9),
        left_indent: Some(15.9),
        ..Paragraph::default()
    };
    let out = html(&paragraph);
    assert!(
        out.contains("padding-left:15.9px;") && !out.contains("text-indent"),
        "{out}"
    );
}

#[test]
fn an_unset_first_line_indent_starts_the_first_line_at_the_edge() {
    let paragraph = Paragraph {
        runs: text("\t•\ttext"),
        left_indent: Some(36.0),
        ..Paragraph::default()
    };
    let out = html(&paragraph);
    assert!(out.contains("padding-left:36.0px;text-indent:-36.0px;"), "{out}");
}

#[test]
fn line_spacing_is_drawn_in_its_own_mode() {
    let spaced = |mode, value| {
        html(&Paragraph {
            runs: text("a"),
            line_spacing: Some(value),
            line_spacing_mode: mode,
            ..Paragraph::default()
        })
    };
    assert!(spaced(LineSpacingMode::Relative, 1.25).contains("line-height:1.500;"));
    assert!(spaced(LineSpacingMode::Exactly, 30.0).contains("line-height:calc(var(--k,1)*30px);"));
    assert!(spaced(LineSpacingMode::AtLeast, 30.0).contains("line-height:max(1.2em,calc(var(--k,1)*30px));"));
    assert!(spaced(LineSpacingMode::Between, 6.0).contains("line-height:calc(1.2em + var(--k,1)*6px);"));
}

#[test]
fn tabs_become_spans_with_the_stops_on_their_paragraph() {
    let stop = |position, alignment| TabStop { position, alignment };
    let paragraph = Paragraph {
        runs: text("\t•\tA page"),
        tab_stops: vec![stop(11.0, TabAlignment::Left), stop(36.0, TabAlignment::Decimal)],
        tab_interval: Some(46.0),
        left_indent: Some(36.0),
        ..Paragraph::default()
    };
    let out = html(&paragraph);
    assert!(out.contains("data-tabs=\"11.00 l,36.00 d\""), "{out}");
    assert!(
        out.contains("data-tab=\"46.00\"") && out.contains("tab-size:46.00px;"),
        "{out}"
    );
    assert_eq!(out.matches("<span class=\"tab\">\t</span>").count(), 2, "{out}");
    let plain = html(&Paragraph {
        runs: text("no tab"),
        tab_interval: Some(46.0),
        ..Paragraph::default()
    });
    assert!(!plain.contains("data-tab"), "{plain}");
}
