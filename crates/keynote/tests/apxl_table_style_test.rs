use iwork_testkit::zip_package;
use keynote::{open_bytes, Color, Fill, Stroke, Table};

fn only_table(slide_body: &str) -> Table {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:slide-list><key:slide>
        <key:page><sf:layers><sf:layer><sf:drawables>{slide_body}</sf:drawables></sf:layer></sf:layers></key:page>
        </key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].tables[0].clone()
}

fn color(r: f64, g: f64, b: f64) -> String {
    format!(r#"<sf:color sfa:r="{r}" sfa:g="{g}" sfa:b="{b}" sfa:a="1"/>"#)
}

fn vector_style(id: &str, width: f64, pattern: &str) -> String {
    format!(
        r#"<sf:vector-style sfa:ID="{id}"><sf:property-map><sf:SFTStrokeProperty><sf:stroke sf:width="{width}">
        {pattern}{}</sf:stroke></sf:SFTStrokeProperty></sf:property-map></sf:vector-style>"#,
        color(0.0, 0.0, 0.0)
    )
}

fn cell_style(id: &str, fill: &str) -> String {
    format!(
        r#"<sf:cell-style sfa:ID="{id}"><sf:property-map><sf:fill>{fill}</sf:fill>
        <sf:SFTCellStylePropertyParagraphStyle><sf:paragraphstyle sfa:ID="{id}-p"><sf:property-map>
        <sf:fontSize><sf:number sfa:number="40"/></sf:fontSize><sf:alignment><sf:number sfa:number="2"/></sf:alignment>
        </sf:property-map></sf:paragraphstyle></sf:SFTCellStylePropertyParagraphStyle></sf:property-map></sf:cell-style>"#
    )
}

/// 3 x 2 Keynote 5 table: one header row, banded rows, a styled cell at (2, 1), body and
/// border vector styles, and one explicit gridline run.
fn styled_table(gridlines: &str) -> Table {
    let solid = r#"<sf:pattern sf:type="solid"/>"#;
    let dashed = r#"<sf:pattern sf:type="pattern"><sf:pattern><sf:element sf:val="2"/><sf:element sf:val="1"/></sf:pattern></sf:pattern>"#;
    let style = format!(
        r#"<sf:tabular-style sfa:ID="ts"><sf:property-map>
        <sf:SFTDefaultHeaderRowCellStyleProperty>{}</sf:SFTDefaultHeaderRowCellStyleProperty>
        <sf:SFTTableBandedRowsProperty><sf:number sfa:number="1"/></sf:SFTTableBandedRowsProperty>
        <sf:SFTTableBandedCellFillProperty>{}</sf:SFTTableBandedCellFillProperty>
        <sf:SFTDefaultBodyVectorStyleProperty>{}</sf:SFTDefaultBodyVectorStyleProperty>
        <sf:SFTDefaultBorderVectorStyleProperty>{}</sf:SFTDefaultBorderVectorStyleProperty>
        <sf:SFTDefaultHeaderBorderVectorStyleProperty>{}</sf:SFTDefaultHeaderBorderVectorStyleProperty>
        <sf:SFTDefaultHeaderSeparatorVectorStyleProperty>{}</sf:SFTDefaultHeaderSeparatorVectorStyleProperty>
        </sf:property-map></sf:tabular-style>"#,
        cell_style("hr", &color(0.0, 0.0, 1.0)),
        color(0.5, 0.5, 0.5),
        vector_style("body", 1.0, solid),
        vector_style("border", 2.0, solid),
        vector_style("hborder", 3.0, solid),
        vector_style("sep", 4.0, dashed),
    );
    only_table(&format!(
        r#"<sf:tabular-info><sf:style><sf:tabular-style-ref sfa:IDREF="ts"/></sf:style>
        <sf:tabular-model sf:num-header-rows="1" sf:num-footer-rows="0" sf:num-header-columns="0">
        <sf:tabular-style-ref sfa:IDREF="ts"/>
        <sf:grid sf:numrows="4" sf:numcols="2"><sf:columns sf:count="2"><sf:grid-column sf:width="30"/>
        <sf:grid-column sf:width="70"/></sf:columns>{gridlines}
        <sf:rows sf:count="4"><sf:grid-row sf:height="10"/><sf:grid-row sf:height="20"/>
        <sf:grid-row sf:height="20"/><sf:grid-row sf:height="20"/></sf:rows>
        <sf:datasource><sf:g sf:ct="513" sf:s="own"/></sf:datasource></sf:grid></sf:tabular-model>
        </sf:tabular-info>{style}{}{}"#,
        cell_style("own", &color(1.0, 1.0, 0.0)),
        vector_style("custom", 5.0, solid),
    ))
}

fn rgb(fill: Option<&Fill>) -> Option<(f64, f64, f64)> {
    match fill? {
        Fill::Color(Color { red, green, blue, .. }) => Some((*red, *green, *blue)),
        _ => None,
    }
}

#[test]
fn apxl_cells_take_area_banded_and_own_fills_and_stored_sizes() {
    let table = styled_table("");
    assert_eq!(table.style.header_rows, 1);
    assert_eq!(table.style.column_widths, vec![30.0, 70.0]);
    assert_eq!(table.style.row_heights, vec![10.0, 20.0, 20.0, 20.0]);
    let fill = |r, c| rgb(table.cell(r, c).unwrap().fill.as_ref());
    assert_eq!(fill(0, 1), Some((0.0, 0.0, 1.0)), "header row");
    assert_eq!(fill(1, 0), None, "first body row");
    assert_eq!(fill(2, 0), Some((0.5, 0.5, 0.5)), "second body row is banded");
    assert_eq!(fill(2, 1), Some((1.0, 1.0, 0.0)), "own style");
    let header = table.cell(0, 0).unwrap();
    assert_eq!(header.text_style.size, Some(40.0), "area paragraph style");
    assert_eq!(header.alignment, Some(keynote::Alignment::Center));
    assert_eq!(
        table.cell(1, 0).unwrap().text_style.size,
        None,
        "no body cell style"
    );
}

#[test]
fn apxl_lines_come_from_the_vector_styles() {
    let table = styled_table("");
    let lines = table.style.lines.as_ref().unwrap();
    let width = |s: Option<&Stroke>| s.map(|s| s.width);
    assert_eq!(width(lines.horizontal(0, 0)), Some(3.0), "header border");
    assert_eq!(width(lines.vertical(2, 0)), Some(3.0), "header border");
    assert_eq!(width(lines.vertical(1, 0)), None, "no header body style");
    let separator = lines.horizontal(1, 1).unwrap();
    assert_eq!(
        separator.dashes,
        vec![8.0, 4.0],
        "dash lengths are in line widths"
    );
    assert_eq!(width(lines.horizontal(2, 0)), Some(1.0), "body");
    assert_eq!(width(lines.vertical(1, 2)), Some(1.0), "body");
    assert_eq!(width(lines.horizontal(4, 1)), Some(2.0), "border");
    assert_eq!(width(lines.vertical(0, 3)), Some(2.0), "border");
}

#[test]
fn apxl_gridline_runs_override_the_style() {
    // Vertical line 1, rows 1 to 2 (stop exclusive), and an empty array for horizontals.
    let table = styled_table(
        r#"<sf:vertical-gridline-styles sf:array-size="3"><sf:style-run sf:gridline-index="1" sf:count="1">
        <sf:vector-style-ref sfa:IDREF="custom" sf:start-index="1" sf:stop-index="3"/></sf:style-run>
        </sf:vertical-gridline-styles><sf:horizontal-gridline-styles sf:array-size="0"/>"#,
    );
    let lines = table.style.lines.as_ref().unwrap();
    let width = |s: Option<&Stroke>| s.map(|s| s.width);
    assert_eq!(width(lines.vertical(1, 1)), Some(5.0));
    assert_eq!(width(lines.vertical(1, 2)), Some(5.0));
    assert_eq!(
        width(lines.vertical(1, 3)),
        Some(1.0),
        "outside the run: the style's"
    );
}

#[test]
fn apxl_pictures_missing_from_the_package_are_dropped() {
    let table = only_table(
        r#"<sf:tabular-info><sf:tabular-model><sf:grid sf:numrows="1" sf:numcols="1"><sf:datasource>
        <sf:g sf:ct="0" sf:s="paper"/></sf:datasource></sf:grid></sf:tabular-model></sf:tabular-info>
        <sf:cell-style sfa:ID="paper"><sf:property-map><sf:fill><sf:textured-fill sf:technique="tile">
        <sf:filtered-image><sf:unfiltered><sf:data sf:path="theme-files/paper.jpg"/></sf:unfiltered>
        </sf:filtered-image></sf:textured-fill></sf:fill></sf:property-map></sf:cell-style>"#,
    );
    let fill = table.cell(0, 0).unwrap().fill.clone();
    assert!(
        matches!(
            fill,
            Some(Fill::Image {
                entry: None,
                tile: true,
                ..
            })
        ),
        "{fill:?}"
    );
}
