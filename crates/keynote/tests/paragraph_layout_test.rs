//! Paragraph layout values beyond alignment and lists: indents, tab stops, line spacing
//! modes, hyphenation (ADR 0039).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, LineSpacingMode, Paragraph, TabAlignment, TabStop};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

/// The first slide's paragraphs of a Keynote 6+ deck whose one text box holds `text` with
/// paragraph style 40 (paragraph properties `props`) from offset 0.
fn iwa_paragraphs(text: &str, props: &ProtoWriter) -> Vec<Paragraph> {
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
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    add(20, 2011, ProtoWriter::new().message(2, &reference(30)));
    let mut entry = ProtoWriter::new();
    entry.varint(1, 0).message(2, &reference(40));
    let mut styles = ProtoWriter::new();
    styles.message(1, &entry);
    let mut storage = ProtoWriter::new();
    storage.string(3, text).message(5, &styles);
    add(30, 2001, &storage);
    add(40, 2022, ProtoWriter::new().message(12, props));
    let deck = open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap();
    deck.slides()[0].text[0].styled.clone()
}

fn float(w: &mut ProtoWriter, field: u32, value: f32) -> &mut ProtoWriter {
    w.fixed32(field, value.to_bits())
}

#[test]
fn iwa_paragraph_properties_hold_indents_tab_stops_and_the_tab_interval() {
    let stop = |position: f32| {
        let mut s = ProtoWriter::new();
        float(&mut s, 1, position);
        s
    };
    let mut tabs = ProtoWriter::new();
    tabs.message(1, &stop(72.0)).message(1, &stop(131.0));
    let mut props = ProtoWriter::new();
    float(&mut props, 4, 36.0);
    float(&mut props, 7, 13.5);
    float(&mut props, 11, 50.25);
    float(&mut props, 19, 8.0);
    props.message(25, &tabs);
    let paragraph = &iwa_paragraphs("a\tb", &props)[0];
    assert_eq!(paragraph.first_line_indent, Some(13.5));
    assert_eq!(paragraph.left_indent, Some(50.25));
    assert_eq!(paragraph.right_indent, Some(8.0));
    assert_eq!(paragraph.tab_interval, Some(36.0));
    let left = |position| TabStop {
        position,
        alignment: TabAlignment::Left,
    };
    assert_eq!(paragraph.tab_stops, vec![left(72.0), left(131.0)]);
    assert_eq!(paragraph.text(), "a\tb");
}

#[test]
fn iwa_line_spacing_keeps_its_mode_and_other_modes_are_not_read_as_multiples() {
    let spacing = |mode: Option<u64>, amount: f32| {
        let mut s = ProtoWriter::new();
        if let Some(mode) = mode {
            s.varint(1, mode);
        }
        float(&mut s, 2, amount);
        let mut props = ProtoWriter::new();
        props.message(13, &s);
        let p = iwa_paragraphs("a", &props).remove(0);
        (p.line_spacing, p.line_spacing_mode)
    };
    assert_eq!(spacing(None, 1.25), (Some(1.25), LineSpacingMode::Relative));
    assert_eq!(spacing(Some(0), 0.5), (Some(0.5), LineSpacingMode::Relative));
    // No public deck stores another mode: not read (ADR 0039).
    assert_eq!(spacing(Some(2), 30.0), (None, LineSpacingMode::Relative));
}

/// Field 21 is the space before and 20 the space after: libetonyek prints 21 as
/// `fo:margin-top`, and a `PowerPoint` deck imported into Keynote stores that program's
/// default space before (20 % of a 32 pt line, 7.68 pt) in 21 (ADR 0039).
#[test]
fn iwa_space_before_is_field_21_and_space_after_field_20() {
    let mut props = ProtoWriter::new();
    float(&mut props, 20, 6.0);
    float(&mut props, 21, 7.68);
    let paragraph = iwa_paragraphs("a", &props).remove(0);
    assert_eq!(
        paragraph.space_before.map(|v| format!("{v:.2}")).as_deref(),
        Some("7.68")
    );
    assert_eq!(paragraph.space_after, Some(6.0));
}

const APXL_HEAD: &str =
    r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a" key:version="92008102400">"#;

fn apxl_paragraphs(properties: &str) -> Vec<Paragraph> {
    let xml = format!(
        r#"{APXL_HEAD}<sf:stylesheet sfa:ID="S">
        <sf:paragraphstyle sfa:ID="P1"><sf:property-map>{properties}</sf:property-map></sf:paragraphstyle>
      </sf:stylesheet>
      <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
      <sf:shape><sf:text><sf:text-storage><sf:text-body>
        <sf:p sf:style="P1">one<sf:tab/>two</sf:p>
      </sf:text-body></sf:text-storage></sf:text></sf:shape>
      </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].text[0].styled.clone()
}

#[test]
fn keynote_2_5_paragraph_styles_hold_indents_tab_stops_and_the_tab_interval() {
    let paragraph = &apxl_paragraphs(
        r#"<sf:firstLineIndent><sf:number sfa:number="12" sfa:type="f"/></sf:firstLineIndent>
        <sf:leftIndent><sf:number sfa:number="30.5" sfa:type="f"/></sf:leftIndent>
        <sf:rightIndent><sf:number sfa:number="4" sfa:type="f"/></sf:rightIndent>
        <sf:defaultTabStops><sf:number sfa:number="46" sfa:type="f"/></sf:defaultTabStops>
        <sf:tabs><sf:tabs sfa:ID="T"><sf:tabstop sf:pos="11" sf:align="left" sf:leader=" "/>
          <sf:tabstop sf:pos="36" sf:align="left"/></sf:tabs></sf:tabs>"#,
    )[0];
    assert_eq!(paragraph.first_line_indent, Some(12.0));
    assert_eq!(paragraph.left_indent, Some(30.5));
    assert_eq!(paragraph.right_indent, Some(4.0));
    assert_eq!(paragraph.tab_interval, Some(46.0));
    let left = |position| TabStop {
        position,
        alignment: TabAlignment::Left,
    };
    assert_eq!(paragraph.tab_stops, vec![left(11.0), left(36.0)]);
    assert_eq!(paragraph.text(), "one\ttwo");
}

#[test]
fn keynote_2_5_tab_stops_resolve_a_reference_and_an_empty_property_clears_them() {
    let with_ref = apxl_paragraphs(
        r#"<sf:tabs><sf:tabs-ref sfa:IDREF="T0"/></sf:tabs>
        <sf:lineSpacing><sf:linespacing sf:amt="1.2" sf:mode="relative"/></sf:lineSpacing>"#,
    );
    // The reference points at nothing stored: no stops, nothing invented.
    assert_eq!(with_ref[0].tab_stops, Vec::<TabStop>::new());
    assert_eq!(with_ref[0].line_spacing, Some(1.2));
    let other_mode =
        apxl_paragraphs(r#"<sf:lineSpacing><sf:linespacing sf:amt="30" sf:mode="exact"/></sf:lineSpacing>"#);
    assert_eq!(other_mode[0].line_spacing, None);
}
