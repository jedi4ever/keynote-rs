//! Keynote 4-5 table extras: cell formats from the cell style (`SFTCellStylePropertyFormatType`
//! with its number or date format), formula text (`fo fs`, `formula-string`) and the table
//! name with its visibility. Layout as in corpus dir 5 `table-format.key`.

use iwork_testkit::zip_package;
use keynote::{open_bytes, FormatKind, Formula, Table};

fn only_table(slide_body: &str) -> Table {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
        <key:page><sf:layers><sf:layer><sf:drawables>{slide_body}</sf:drawables></sf:layer></sf:layers></key:page>
        </key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].tables[0].clone()
}

/// A Keynote 5 cell style with format kind `kind` and `format` property elements.
fn style(id: &str, kind: u32, format: &str) -> String {
    format!(
        r#"<sf:cell-style sfa:ID="{id}"><sf:property-map><sf:SFTCellStylePropertyFormatType>
        <sf:number sfa:number="{kind}" sfa:type="i"/></sf:SFTCellStylePropertyFormatType>{format}
        </sf:property-map></sf:cell-style>"#
    )
}

fn table() -> Table {
    let money = style(
        "money",
        257,
        r##"<sf:SFTCellStylePropertyNumberFormat><sf:number-format sfa:ID="nf" sf:format-type="1"
        sf:format-string="#,##0.00&#xA0;&#xA4;;-#,##0.00&#xA0;&#xA4;" sf:format-decimal-places="2"
        sf:format-currency-code="CZK" sf:format-show-thousands-separator="true"/>
        </sf:SFTCellStylePropertyNumberFormat>"##,
    );
    let date = style(
        "date",
        261,
        r#"<sf:SFTCellStylePropertyDateTimeFormat><sf:date-format-ref sfa:IDREF="df"/>
        </sf:SFTCellStylePropertyDateTimeFormat>"#,
    );
    only_table(&format!(
        r#"<sf:tabular-info><sf:tabular-model sf:name="Prices" sf:name-is-visible="true">
        <sf:grid sf:numrows="1" sf:numcols="3"><sf:datasource>
        <sf:n sf:s="money" sf:v="1234.5" sf:ct="0"/>
        <sf:d sf:s="date" sf:cell-date="283996800"/>
        <sf:f><sf:fo sf:fs="=CLEAN(&quot;abcd&quot;)"/><sf:r><sf:rt><sf:ct sfa:s="abcd"/></sf:rt></sf:r></sf:f>
        </sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:stylesheet sfa:ID="sheet">{money}{date}</sf:stylesheet>
        <sf:date-format sfa:ID="df" sf:fmt="dd.MM.yy H:mm"/>"#
    ))
}

#[test]
fn cells_show_their_style_format() {
    let table = table();
    let money = table.cell(0, 0).unwrap();
    assert_eq!(money.format.as_ref().map(|f| f.kind), Some(FormatKind::Currency));
    assert_eq!(money.shown_text(), "1,234.50\u{a0}CZK");
    // 283996800 s after 2001-01-01 = 2010-01-01 00:00 (libetonyek prints 1/1/2010).
    assert_eq!(table.cell(0, 1).unwrap().shown_text(), "01.01.10 0:00");
}

#[test]
fn formula_text_and_table_name_are_read() {
    let table = table();
    let formula = table.cell(0, 2).unwrap();
    assert_eq!(formula.formula, Some(Formula::Text("=CLEAN(\"abcd\")".into())));
    assert_eq!(formula.shown_text(), "abcd");
    assert_eq!(table.name.as_deref(), Some("Prices"));
    assert_eq!(table.name_shown, Some(true));
}
