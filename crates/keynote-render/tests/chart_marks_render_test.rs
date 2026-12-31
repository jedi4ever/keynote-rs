//! Series symbols, legend symbols, number formats and the second value axis of charts
//! as drawn (ADR 0042; Keynote's own pictures in dirs 2-4 `charts.key`).

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

const BLUE: &str = r#"<sf:color sfa:r="0" sfa:g="0" sfa:b="1" sfa:a="1"/><sf:pattern sf:type="solid"/>"#;

/// One slide with a chart of `kind`: two series by row over four categories; `series`
/// is the property map body of the theme's only series style, `chart` extra properties
/// of the chart style.
fn deck(kind: u32, chart: &str, series: &str, bag: &str) -> Presentation {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFCValueAxisNumberOfStepsProperty><sf:number sfa:number="4" sfa:type="i"/></sf:SFCValueAxisNumberOfStepsProperty>
          <sf:SFCNumberOfDefinedSeriesStylesProperty><sf:number sfa:number="1" sfa:type="i"/></sf:SFCNumberOfDefinedSeriesStylesProperty>
          {chart}
          <sf:Series_0><sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
            <sf:SFC2DLineStrokeProperty><sf:stroke sf:width="6">{BLUE}</sf:stroke></sf:SFC2DLineStrokeProperty>
            <sf:SFC2DMixedLineStrokeProperty><sf:stroke sf:width="6">{BLUE}</sf:stroke></sf:SFC2DMixedLineStrokeProperty>
            <sf:SFC2DMixedColumnFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DMixedColumnFillProperty>
            {series}
          </sf:property-map></sf:chart-series-style></sf:Series_0>
        </sf:property-map></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:chart-info sf:chart-type="{kind}"><sf:geometry><sf:size sfa:w="800" sfa:h="400"/><sf:position sfa:x="100" sfa:y="200"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="CD"/></sf:style>
        <sf:chart-model sf:chart-direction="0"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="17" sfa:type="f"/><sf:number sfa:number="55" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="26" sfa:type="f"/><sf:number sfa:number="43" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="53" sfa:type="f"/><sf:number sfa:number="70" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="96" sfa:type="f"/><sf:number sfa:number="58" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/><sf:string sfa:string="2008"/><sf:string sfa:string="2009"/><sf:string sfa:string="2010"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="Region 1"/><sf:string sfa:string="Region 2"/></sf:chart-row_names>
        {bag}</sf:chart-model>
        <sf:chart-legendInfo><sf:geometry><sf:size sfa:w="800" sfa:h="30"/><sf:position sfa:x="100" sfa:y="160"/></sf:geometry></sf:chart-legendInfo>
        </sf:chart-info></sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap()
}

fn html(deck: &Presentation) -> String {
    keynote_render::slide_html(deck, 0, &|e: &str| format!("media/{e}"))
}

const LINE_SYMBOL: &str = r#"<sf:SFC2DLineDataPointSymbolProperty><sf:number sfa:number="1" sfa:type="i"/></sf:SFC2DLineDataPointSymbolProperty>
  <sf:SFC2DLineDataPointFillProperty><sf:color sfa:w="1" sfa:a="1"/></sf:SFC2DLineDataPointFillProperty>
  <sf:SFC2DLineDataPointStrokeProperty><sf:stroke sf:width="6"><sf:color sfa:r="0" sfa:g="0" sfa:b="1" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DLineDataPointStrokeProperty>"#;

#[test]
fn line_symbols_are_rings_on_every_value_and_in_the_legend() {
    let html = html(&deck(13, "", LINE_SYMBOL, ""));
    // Keynote's picture: a ring 20 pt across with a 6 pt stroke (14 pt circle) per value.
    let rings = html
        .matches("r=\"7.00\" fill=\"rgba(255,255,255,1)\" stroke=\"rgba(0,0,255,1)\" stroke-width=\"6\"")
        .count();
    assert_eq!(rings, 8, "two series x four values: {html}");
    // The legend draws a short line with a smaller ring for each line series, no square.
    assert_eq!(html.matches("class=\"kn-legend-line\"").count(), 2, "{html}");
    assert!(
        !html.contains("<rect"),
        "no square swatches for line series: {html}"
    );
}

#[test]
fn no_symbol_draws_no_marks() {
    let html = html(&deck(13, "", "", ""));
    assert!(!html.contains("<circle"), "{html}");
}

#[test]
fn scatter_plus_symbols_are_two_crossing_strokes() {
    let symbol = r#"<sf:SFC2DScatterDataPointSymbolProperty><sf:number sfa:number="7" sfa:type="i"/></sf:SFC2DScatterDataPointSymbolProperty>
      <sf:SFC2DScatterDataPointSymbolSizeProperty><sf:number sfa:number="10" sfa:type="i"/></sf:SFC2DScatterDataPointSymbolSizeProperty>
      <sf:SFC2DScatterDataPointStrokeProperty><sf:stroke sf:width="2"><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DScatterDataPointStrokeProperty>"#;
    let html = html(&deck(21, "", symbol, ""));
    // One series (the two rows are paired): four points, each a 6 pt plus of 2 pt strokes,
    // and the legend's own plus.
    let pluses = html.matches("class=\"kn-symbol-plus\"").count();
    assert_eq!(pluses, 4 + 1, "{html}");
    assert!(
        html.contains("stroke=\"rgba(255,0,0,1)\" stroke-width=\"2\""),
        "{html}"
    );
    assert!(html.contains("h6.00"), "6 pt across: {html}");
}

#[test]
fn value_axis_labels_and_pie_labels_follow_the_stored_number_formats() {
    let axis = r#"<sf:SFCValueAxisNumberFormatProperty><sf:number-format sf:format-type="1" sf:format-string="¤#,##0.00" sf:format-decimal-places="2" sf:format-currency-code="USD" sf:format-show-thousands-separator="true"/></sf:SFCValueAxisNumberFormatProperty>
      <sf:SFCShowPieLabelAsPercentageProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCShowPieLabelAsPercentageProperty>"#;
    let column = html(&deck(2, axis, "", ""));
    for label in [">$0.00<", ">$25.00<", ">$100.00<"] {
        assert!(column.contains(label), "{label} in {column}");
    }
    let percent = r##"<sf:SFCPieShowValueLabelProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCPieShowValueLabelProperty>
      <sf:SFCSeriesValueLabelPieNumberFormatProperty><sf:number-format sf:format-type="2" sf:format-string="#,##0&#xA0;%;-#,##0&#xA0;%" sf:format-decimal-places="0" sf:format-show-thousands-separator="false"/></sf:SFCSeriesValueLabelPieNumberFormatProperty>"##;
    let pie = html(&deck(1, axis, percent, ""));
    // Region 1 has 17 of 17 + 55: 24 %; Region 2 76 %.
    assert!(
        pie.contains(">24\u{a0}%<") && pie.contains(">76\u{a0}%<"),
        "{pie}"
    );
}

#[test]
fn the_second_value_axis_runs_from_0_to_its_highest_value() {
    let bag = r#"<sf:model-property-bag><sfa:pair><sfa:key sfa:string="SFCChartModelSeriesStorageKey"/><sfa:value>
      <sfa:mutable-dictionary>
        <sfa:pair><sfa:key sfa:string="SFC2DMixedChartSeriesTypeProperty"/><sfa:value sfa:number="0" sfa:type="i"/></sfa:pair>
        <sfa:pair><sfa:key sfa:string="SFC2DPlotSeriesOnYAxisProperty"/><sfa:value sfa:number="1" sfa:type="i"/></sfa:pair>
      </sfa:mutable-dictionary>
      <sfa:mutable-dictionary>
        <sfa:pair><sfa:key sfa:string="SFC2DMixedChartSeriesTypeProperty"/><sfa:value sfa:number="2" sfa:type="i"/></sfa:pair>
        <sfa:pair><sfa:key sfa:string="SFC2DPlotSeriesOnYAxisProperty"/><sfa:value sfa:number="2" sfa:type="i"/></sfa:pair>
      </sfa:mutable-dictionary></sfa:value></sfa:pair></sf:model-property-bag>"#;
    let html = html(&deck(24, "", "", bag));
    // Keynote's picture of dir 5 slide 19: left 0-100 for the line, right 0-70 in 17.5s.
    for label in [">100<", ">17.5<", ">52.5<", ">70<"] {
        assert!(html.contains(label), "{label} in {html}");
    }
    assert!(!html.contains(">80<"), "{html}");
}
