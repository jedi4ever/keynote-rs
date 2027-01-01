use keynote::{CharStyle, Color, ListLabel, Paragraph, Run};

fn list(label: ListLabel) -> Paragraph {
    Paragraph {
        runs: vec![Run {
            text: "point".to_owned(),
            style: CharStyle {
                size: Some(20.0),
                ..CharStyle::default()
            },
            link: None,
            picture: None,
        }],
        label: Some(label),
        ..Paragraph::default()
    }
}

fn html(paragraph: &Paragraph) -> String {
    let mut out = String::new();
    let url = |entry: &str| format!("media/{entry}");
    crate::html_paragraph::paragraph_html_marked(paragraph, None, Some(&url), &mut out);
    out
}

/// Keynote 2-5 `listTextIndents` count from the label indent: dir 3 `bullets.key` stores
/// label indents 25, 60, 95 with text indent 45 on every level.
#[test]
fn keynote_2_5_text_starts_its_text_indent_after_the_label() {
    let mut paragraph = list(ListLabel::Bullet("•".to_owned()));
    paragraph.label_indent = Some(60.0);
    paragraph.text_indent = Some(45.0);
    let out = html(&paragraph);
    assert!(out.contains("padding-left:105.0px;"), "{out}");
    assert!(out.contains("margin-left:-45.0px;min-width:45.0px"), "{out}");
}

#[test]
fn a_label_takes_its_own_colour_and_font() {
    let mut paragraph = list(ListLabel::Bullet("➢".to_owned()));
    paragraph.label_color = Some(Color::new(0.0, 0.0, 1.0, 1.0));
    paragraph.label_font = Some("ZapfDingbatsITC".to_owned());
    let out = html(&paragraph);
    let label = &out[out.find("class=\"label\"").unwrap()..];
    let label = &label[..label.find("</span>").unwrap()];
    assert!(label.contains("color:rgba(0,0,255,1)"), "{label}");
    assert!(label.contains("font-family:'ZapfDingbatsITC'"), "{label}");
    let text = &out[out.find("</span>").unwrap()..];
    assert!(!text.contains("rgba(0,0,255"), "{out}");
}

#[test]
fn a_stored_picture_bullet_is_drawn_from_its_entry() {
    let out = html(&list(ListLabel::Image(Some("Data/dot-1.png".to_owned()))));
    assert!(out.contains("data-label=\"picture\""), "{out}");
    assert!(
        out.contains("<img alt=\"\" src=\"media/Data/dot-1.png\""),
        "{out}"
    );
    assert!(!out.contains('•'), "{out}");
}

#[test]
fn a_theme_picture_bullet_is_drawn_as_its_stand_in_or_a_dot() {
    let mut known = list(ListLabel::Image(None));
    known.label_asset = Some("bullets/bullet_gbutton_gray".to_owned());
    let out = html(&known);
    assert!(
        out.contains("data-label=\"theme\"") && out.contains("<svg"),
        "{out}"
    );
    let mut unknown = list(ListLabel::Image(None));
    unknown.label_asset = Some("bullets/bullet_unknown".to_owned());
    let out = html(&unknown);
    assert!(out.contains("data-label=\"dot\"") && out.contains('•'), "{out}");
}

/// A label drawn larger or smaller than its text keeps its middle where the text's x-height
/// middle is (Keynote 2-5 `bullets.key` scale 1.71; libetonyek prints `vertical-pos:
/// center`), not on the baseline.
#[test]
fn a_scaled_text_label_stays_centred_on_the_text() {
    let mut paragraph = list(ListLabel::Bullet("•".to_owned()));
    paragraph.label_scale = Some(2.0);
    let out = html(&paragraph);
    assert!(out.contains("vertical-align:calc(var(--k,1)*-5.2px)"), "{out}");
    paragraph.label_scale = Some(1.0);
    assert!(!html(&paragraph).contains("vertical-align"));
}

/// Keynote 6+ stores a label's width in ems of the text, so in a shrink-to-fit box the text
/// indent shrinks with the text (own decks: a list shrunk to 0.4 starts its text 46 pt after
/// the bullet, not the unshrunk 117 pt); the label indent is in points and stays.
#[test]
fn a_label_width_in_ems_shrinks_with_the_text() {
    let mut paragraph = list(ListLabel::Bullet("•".to_owned()));
    paragraph.label_indent = Some(10.0);
    paragraph.label_width = Some(1.5);
    let out = html(&paragraph);
    assert!(
        out.contains("padding-left:calc(10.0px + var(--k,1)*30.0px);"),
        "{out}"
    );
    let label = "margin-left:calc(var(--k,1)*-30.0px);min-width:calc(var(--k,1)*30.0px)";
    assert!(out.contains(label), "{out}");
}

/// A label wider than its stored width pushes its text along (Keynote: "10." in a list
/// whose labels are 0.78 em wide is followed directly by its text, not drawn under it).
#[test]
fn a_label_wider_than_its_width_pushes_the_text() {
    let mut paragraph = list(ListLabel::Number("10.".to_owned()));
    paragraph.label_width = Some(0.78);
    let out = html(&paragraph);
    assert!(out.contains(";min-width:calc(var(--k,1)*"), "{out}");
    assert!(!out.contains(";width:"), "{out}");
}
