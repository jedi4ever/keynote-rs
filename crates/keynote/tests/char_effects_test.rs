//! Character effects of Keynote 2-5 text (ADR 0038): tracking, underline, strike-through,
//! outline, superscript / subscript / baseline shift, capitals and highlight.

use std::fmt::Write as _;

use iwork_testkit::zip_package;
use keynote::{open_bytes, Capitals, Ligatures, Run, Script, TextEffects, TextLine};

fn style(id: &str, properties: &str) -> String {
    format!(
        r#"<sf:characterstyle sfa:ID="{id}"><sf:property-map>{properties}</sf:property-map></sf:characterstyle>"#
    )
}

fn number(name: &str, value: &str) -> String {
    format!(r#"<sf:{name}><sf:number sfa:number="{value}" sfa:type="i"/></sf:{name}>"#)
}

/// One text box: paragraph style `P` (`paragraph` properties) with one span per character
/// style `(id, properties)`, the span's text being its id.
fn runs(paragraph: &str, spans: &[(&str, String)]) -> Vec<Run> {
    let styles: String = spans.iter().map(|(id, p)| style(id, p)).collect();
    let mut body = String::new();
    for (id, _) in spans {
        let _ = write!(body, r#"<sf:span sf:style="{id}">{id}</sf:span>"#);
    }
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
      <key:stylesheet sfa:ID="S"><sf:styles>
        <sf:paragraphstyle sfa:ID="P"><sf:property-map>{paragraph}</sf:property-map></sf:paragraphstyle>
      </sf:styles><sf:anon-styles>{styles}</sf:anon-styles></key:stylesheet>
      <key:page><sf:layers><sf:layer><sf:drawables><sf:shape><sf:text><sf:text-storage>
        <sf:stylesheet-ref sfa:IDREF="S"/><sf:text-body><sf:p sf:style="P">{body}</sf:p></sf:text-body>
      </sf:text-storage></sf:text></sf:shape></sf:drawables></sf:layer></sf:layers></key:page>
      </key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].text[0].styled[0].runs.clone()
}

fn effects_of<'r>(runs: &'r [Run], text: &str) -> &'r TextEffects {
    &runs.iter().find(|r| r.text == text).unwrap().style.effects
}

#[test]
fn keynote_2_5_lines_outline_and_capitals_are_read_and_inherit() {
    let paragraph = number("underline", "1") + &number("capitalization", "1");
    let spans = [
        ("plain", String::new()),
        ("struck", number("strikethru", "1") + &number("underline", "0")),
        ("hollow", number("outline", "1")),
        ("small", number("capitalization", "2")),
        ("title", number("capitalization", "3")),
        ("unset", "<sf:underline/><sf:capitalization/>".to_owned()),
    ];
    let runs = runs(&paragraph, &spans);
    let plain = effects_of(&runs, "plain");
    assert_eq!(
        (plain.underline, plain.capitals),
        (Some(TextLine::Single), Some(Capitals::AllCaps))
    );
    let struck = effects_of(&runs, "struck");
    assert_eq!(
        (struck.strikethrough, struck.underline),
        (Some(TextLine::Single), Some(TextLine::None))
    );
    assert_eq!(effects_of(&runs, "hollow").outline, Some(true));
    assert_eq!(effects_of(&runs, "small").capitals, Some(Capitals::SmallCaps));
    assert_eq!(effects_of(&runs, "title").capitals, Some(Capitals::TitleCaps));
    let unset = effects_of(&runs, "unset");
    assert_eq!((unset.underline, unset.capitals), (None, None));
}

#[test]
fn keynote_2_5_tracking_baseline_and_highlight_are_read() {
    let tracking = r#"<sf:tracking><sf:number sfa:number="-0.01" sfa:type="f"/></sf:tracking>"#;
    let shift = r#"<sf:baselineShift><sf:number sfa:number="1.5" sfa:type="f"/></sf:baselineShift>"#;
    let highlight =
        r#"<sf:textBackground><sf:color sfa:r="1" sfa:g="1" sfa:b="0" sfa:a="1"/></sf:textBackground>"#;
    let spans = [
        ("tight", tracking.to_owned()),
        ("up", number("superscript", "1")),
        ("down", number("superscript", "2")),
        ("raised", shift.to_owned() + "<sf:superscript/>"),
        ("marked", highlight.to_owned()),
    ];
    let runs = runs(&number("superscript", "0"), &spans);
    assert_eq!(effects_of(&runs, "tight").tracking, Some(-0.01));
    assert_eq!(effects_of(&runs, "up").script, Some(Script::Superscript));
    assert_eq!(effects_of(&runs, "down").script, Some(Script::Subscript));
    let raised = effects_of(&runs, "raised");
    assert_eq!((raised.script, raised.baseline_shift), (None, Some(1.5)));
    assert_eq!(effects_of(&runs, "tight").script, Some(Script::Normal));
    let marked = effects_of(&runs, "marked").highlight.unwrap();
    assert_eq!(
        format!("{:.1} {:.1} {:.1}", marked.red, marked.green, marked.blue),
        "1.0 1.0 0.0"
    );
}

/// Ligatures (ADR 0045): dir 3 `text-long.key` stores 0 on its body paragraph style.
#[test]
fn keynote_2_5_ligatures_are_read_and_inherit() {
    let spans = [
        ("plain", String::new()),
        ("all", number("ligatures", "2")),
        ("default", number("ligatures", "1")),
    ];
    let runs = runs(&number("ligatures", "0"), &spans);
    assert_eq!(effects_of(&runs, "plain").ligatures, Some(Ligatures::None));
    assert_eq!(effects_of(&runs, "all").ligatures, Some(Ligatures::All));
    assert_eq!(effects_of(&runs, "default").ligatures, Some(Ligatures::Default));
}
