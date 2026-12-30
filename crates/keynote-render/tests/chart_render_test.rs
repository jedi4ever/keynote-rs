//! Charts render as inline SVG in their frame and as a data table in Markdown.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

/// One slide with a chart of `kind` (Keynote 5 code): series by row, two series (red,
/// green) over three categories; the column fill of series 1 is a stored tile picture.
fn deck(kind: u32) -> Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFCValueAxisNumberOfStepsProperty><sf:number sfa:number="4" sfa:type="i"/></sf:SFCValueAxisNumberOfStepsProperty>
          <sf:SFC2DShowValueDirectionGridLinesProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFC2DShowValueDirectionGridLinesProperty>
          <sf:SFC2DValueDirectionGridLineStrokeProperty><sf:stroke sf:width="1"><sf:color sfa:w="0.5" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DValueDirectionGridLineStrokeProperty>
          <sf:SFCShowPieLabelAsPercentageProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCShowPieLabelAsPercentageProperty>
          <sf:Series_0><sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
            <sf:SFC2DColumnFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DColumnFillProperty>
            <sf:SFC2DPieFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DPieFillProperty>
            <sf:SFC2DLineStrokeProperty><sf:stroke sf:width="6"><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DLineStrokeProperty>
            <sf:SFCPieShowValueLabelProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCPieShowValueLabelProperty>
          </sf:property-map></sf:chart-series-style></sf:Series_0>
          <sf:Series_1><sf:chart-series-style sfa:ID="S1" sf:ident="Series_1"><sf:property-map>
            <sf:SFC2DColumnFillProperty><sf:textured-fill sf:technique="tile"><sf:filtered-image><sf:unfiltered><sf:size sfa:w="300" sfa:h="300"/><sf:data sf:path="theme-files/tile.jpg"/></sf:unfiltered></sf:filtered-image></sf:textured-fill></sf:SFC2DColumnFillProperty>
            <sf:SFC2DPieFillProperty><sf:color sfa:r="0" sfa:g="1" sfa:b="0" sfa:a="1"/></sf:SFC2DPieFillProperty>
            <sf:SFC2DLineStrokeProperty><sf:stroke sf:width="6"><sf:color sfa:r="0" sfa:g="1" sfa:b="0" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DLineStrokeProperty>
          </sf:property-map></sf:chart-series-style></sf:Series_1>
        </sf:property-map></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:chart-info sf:chart-type="{kind}"><sf:geometry><sf:size sfa:w="400" sfa:h="300"/><sf:position sfa:x="100" sfa:y="200"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="CD"/></sf:style>
        <sf:chart-model sf:chart-direction="0"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="10" sfa:type="f"/><sf:number sfa:number="30" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="20" sfa:type="f"/><sf:number sfa:number="40" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="96" sfa:type="f"/><sf:number sfa:number="50" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/><sf:string sfa:string="2008"/><sf:string sfa:string="A|B"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="North"/><sf:string sfa:string="South"/></sf:chart-row_names>
        </sf:chart-model>
        <sf:chart-legendInfo><sf:geometry><sf:size sfa:w="400" sfa:h="30"/><sf:position sfa:x="100" sfa:y="160"/></sf:geometry></sf:chart-legendInfo>
        </sf:chart-info></sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let entries: [(&str, &[u8]); 2] = [("index.apxl", xml.as_bytes()), ("theme-files/tile.jpg", b"jpeg")];
    open_bytes(zip_package(&entries, false)).unwrap()
}

fn html(deck: &Presentation) -> String {
    keynote_render::slide_html(deck, 0, &|e: &str| format!("media/{e}"))
}

#[test]
fn a_column_chart_is_an_svg_in_its_frame_with_bars_gridlines_and_legend() {
    let deck = deck(2);
    let html = html(&deck);
    assert!(
        html.contains("class=\"chart\" style=\"left:100px;top:200px;width:400px;height:300px\""),
        "{html}"
    );
    assert!(html.contains("<svg"), "{html}");
    // Six bars: three red, three painted with the tile picture.
    assert_eq!(
        html.matches("fill=\"rgba(255,0,0,1)\"").count(),
        3 + 1,
        "bars + legend swatch: {html}"
    );
    assert!(html.contains("href=\"media/theme-files/tile.jpg\""), "{html}");
    // 96 over 4 steps: a step of 25, labels 0 to 100.
    for label in [">0<", ">25<", ">50<", ">75<", ">100<"] {
        assert!(html.contains(label), "{label} in {html}");
    }
    assert!(html.contains(">North<") && html.contains(">South<") && html.contains(">2008<"));
    assert!(
        html.contains("stroke=\"rgba(128,128,128,1)\""),
        "gridlines: {html}"
    );
}

#[test]
fn every_kind_draws_something() {
    for (kind, mark) in [
        (1, "<path"),
        (3, "<rect"),
        (4, "<rect"),
        (11, "<path"),
        (13, "<polyline"),
        (21, "<circle"),
    ] {
        let html = html(&deck(kind));
        assert!(html.contains(mark), "kind {kind}: {html}");
    }
    let pie = html(&deck(1));
    // Pie of three series (direction 0: rows are series -> 2 wedges); labels in percent.
    assert!(pie.contains("%<"), "{pie}");
}

#[test]
fn markdown_lists_the_chart_data_as_a_table() {
    let markdown = deck(2).to_markdown();
    assert!(markdown.contains("| Chart | 2007 | 2008 | A\\|B |"), "{markdown}");
    assert!(markdown.contains("| North | 10 | 20 | 96 |"), "{markdown}");
    assert!(markdown.contains("| South | 30 | 40 | 50 |"), "{markdown}");
}
