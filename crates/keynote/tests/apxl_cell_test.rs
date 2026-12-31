//! Keynote 4-5 table cells: own cell styles named by a `cell-style-ref` child (Keynote 4)
//! and rich text in `cell-storage` (several runs and paragraphs).

use iwork_testkit::zip_package;
use keynote::{open_bytes, Alignment, CellValue, Table};

fn only_table(slide_body: &str) -> Table {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
        <key:page><sf:layers><sf:layer><sf:drawables>{slide_body}</sf:drawables></sf:layer></sf:layers></key:page>
        </key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].tables[0].clone()
}

/// A 3 x 1 Keynote 4 table with banded rows; `cells` are the datasource's cells.
fn banded_table(cells: &str, extra: &str) -> Table {
    only_table(&format!(
        r#"<sf:tabular-info><sf:style><sf:tabular-style-ref sfa:IDREF="ts"/></sf:style>
        <sf:tabular-model sf:num-header-rows="0"><sf:grid sf:numrows="3" sf:numcols="1">
        <sf:datasource>{cells}</sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:stylesheet sfa:ID="sheet"><sf:tabular-style sfa:ID="ts"><sf:property-map>
        <sf:SFTDefaultBodyCellStyleProperty><sf:cell-style sfa:ID="body" sf:ident="body-id"><sf:property-map>
        <sf:fill><sf:null/></sf:fill></sf:property-map></sf:cell-style></sf:SFTDefaultBodyCellStyleProperty>
        <sf:SFTTableBandedRowsProperty><sf:number sfa:number="1"/></sf:SFTTableBandedRowsProperty>
        <sf:SFTTableBandedCellFillProperty><sf:color sfa:r="0.5" sfa:g="0.5" sfa:b="0.5" sfa:a="0.3"/>
        </sf:SFTTableBandedCellFillProperty></sf:property-map></sf:tabular-style>
        <sf:cell-style sfa:ID="own" sf:parent-ident="body-id"><sf:property-map/></sf:cell-style>
        </sf:stylesheet>{extra}"#
    ))
}

#[test]
fn keynote_4_cells_name_their_own_style_in_a_cell_style_ref() {
    // corpus: dir 4 `styles.key` (every cell has a `cell-style-ref`; libetonyek prints no band,
    // like the same table saved by Keynote 5 with `sf:s`, whose thumbnail shows none).
    let cell = |row: u32| {
        format!(
            r#"<sf:generic-cell sf:col="0" sf:row="{row}"><sf:cell-style-ref sfa:IDREF="own"/></sf:generic-cell>"#
        )
    };
    let styled = banded_table(&(cell(0) + &cell(1) + &cell(2)), "");
    let own = styled.cell(1, 0).unwrap();
    assert_eq!(
        own.fill, None,
        "own style (no fill along its chain) wins over the band"
    );
    let plain = banded_table(
        r#"<sf:generic-cell sf:col="0" sf:row="0"/><sf:generic-cell sf:col="0" sf:row="1"/>"#,
        "",
    );
    assert!(plain.cell(1, 0).unwrap().fill.is_some(), "no own style: banded");
}

#[test]
fn cells_take_vertical_alignment_and_padding_from_their_layout_style() {
    // corpus: dir 5 `table-text.key` (verticalAlignment 1 and 4 pt padding: libetonyek's
    // `style:vertical-align: middle`, `fo:padding-*: 4pt`).
    let table = only_table(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1"><sf:datasource>
        <sf:g sf:ct="0" sf:s="own"/></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:cell-style sfa:ID="own"><sf:property-map><sf:SFTCellStylePropertyLayoutStyle>
        <sf:layoutstyle sfa:ID="own-l"><sf:property-map><sf:verticalAlignment><sf:number sfa:number="1"/>
        </sf:verticalAlignment><sf:padding><sf:padding sf:top="4" sf:left="1" sf:bottom="3" sf:right="2"/>
        </sf:padding></sf:property-map></sf:layoutstyle></sf:SFTCellStylePropertyLayoutStyle>
        </sf:property-map></sf:cell-style>"#,
    );
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(cell.vertical, Some(keynote::VerticalAlign::Middle));
    assert_eq!(
        cell.padding.map(|p| format!("{p:?}")),
        Some("[1.0, 4.0, 2.0, 3.0]".to_owned())
    );
}

#[test]
fn keynote_2_and_3_cells_keep_their_runs() {
    // corpus: dir 3 `text-table.key` (libetonyek prints the cell's spans with their styles).
    let side = |id: &str, axis: u8, along: u8| {
        format!(
            r#"<sf:table-vector sfa:ID="{id}" sf:tableVectorAxis="{axis}" sf:tableVectorAlong="{along}"/>"#
        )
    };
    let table = only_table(&format!(
        r#"<sf:table-info><sf:tableInfoTable>{}{}{}{}<sf:table-cell><sf:tableCellMinXSide-ref sfa:IDREF="x0"/>
        <sf:tableCellMaxXSide-ref sfa:IDREF="x1"/><sf:tableCellMinYSide-ref sfa:IDREF="y0"/>
        <sf:tableCellMaxYSide-ref sfa:IDREF="y1"/><sf:tableCellContent><sf:text-storage><sf:text-body>
        <sf:p>plain <sf:span sf:style="bold">bold</sf:span></sf:p></sf:text-body></sf:text-storage>
        </sf:tableCellContent></sf:table-cell></sf:tableInfoTable></sf:table-info>
        <sf:characterstyle sfa:ID="bold"><sf:property-map><sf:bold><sf:number sfa:number="1"/>
        </sf:bold></sf:property-map></sf:characterstyle>"#,
        side("x0", 1, 0),
        side("x1", 1, 50),
        side("y0", 0, 0),
        side("y1", 0, 20)
    ));
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(cell.value, CellValue::Text("plain bold".to_owned()));
    let runs = &cell.paragraphs[0].runs;
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert_eq!((runs[1].text.as_str(), runs[1].style.bold), ("bold", Some(true)));
}

#[test]
fn rich_text_cells_keep_runs_paragraphs_and_alignment() {
    // corpus: dir 5 `table-text.key` (libetonyek prints one span per character style and the
    // paragraph style's centring).
    let table = only_table(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1"><sf:datasource>
        <sf:t sf:ct="0"><sf:ct><sf:so><sf:text-body><sf:p sf:style="centred">text in <sf:span
        sf:style="italic">italic</sf:span><sf:br/></sf:p><sf:p sf:style="centred">Next line</sf:p>
        </sf:text-body></sf:so></sf:ct></sf:t></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:paragraphstyle sfa:ID="centred"><sf:property-map><sf:alignment><sf:number sfa:number="2"/>
        </sf:alignment><sf:fontSize><sf:number sfa:number="36"/></sf:fontSize></sf:property-map></sf:paragraphstyle>
        <sf:characterstyle sfa:ID="italic"><sf:property-map><sf:italic><sf:number sfa:number="1"/>
        </sf:italic></sf:property-map></sf:characterstyle>"#,
    );
    let cell = table.cell(0, 0).unwrap();
    assert_eq!(
        cell.value,
        CellValue::Text("text in italic\nNext line".to_owned()),
        "the value stays plain text"
    );
    assert_eq!(cell.paragraphs.len(), 2, "{:?}", cell.paragraphs);
    let first = &cell.paragraphs[0];
    assert_eq!(first.alignment, Some(Alignment::Center));
    assert_eq!(first.runs.len(), 2, "{:?}", first.runs);
    assert_eq!(first.runs[1].text, "italic");
    assert_eq!(first.runs[1].style.italic, Some(true));
    assert_eq!(first.runs[0].style.size, Some(36.0));
    assert_eq!(cell.paragraphs[1].text(), "Next line");
    assert_eq!(
        cell.paragraphs[1].blank_before, 0,
        "a break that ends its `sf:p` ends that paragraph only (libetonyek: no empty line)"
    );
}
