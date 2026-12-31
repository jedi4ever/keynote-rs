//! Series symbols, number formats and scatter series names of Keynote 2-5 charts
//! (facts: `docs/format/charts.md`; decision: ADR 0042).

use iwork_testkit::zip_package;
use keynote::{open_bytes, Chart, ChartKind, NumberFormat};

const STROKE: &str = r#"<sf:stroke sf:width="6"><sf:color sfa:r="0" sfa:g="0" sfa:b="1" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke>"#;

/// A Keynote 5 deck whose theme sets the symbol, data point paint and number formats as
/// Keynote 5's default theme does, with one `chart-info` of `kind` (two rows, four columns).
fn chart(kind: u32, direction: u32) -> Chart {
    chart_with(kind, direction, &|xml| xml)
}

/// As `chart`, with the presentation XML passed through `edit` first.
fn chart_with(kind: u32, direction: u32, edit: &dyn Fn(String) -> String) -> Chart {
    let percent = r##"<sf:number-format sf:format-type="2" sf:format-string="#,##0&#xA0;%;-#,##0&#xA0;%" sf:format-decimal-places="0" sf:format-currency-code="CZK" sf:format-show-thousands-separator="false"/>"##;
    let xml = format!(
        r##"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFCValueAxisNumberFormatProperty><sf:number-format sfa:ID="F1" sf:format-type="0" sf:format-string="#,##0.###;-#,##0.###" sf:format-decimal-places="65534" sf:format-currency-code="CZK" sf:format-show-thousands-separator="false"/></sf:SFCValueAxisNumberFormatProperty>
          <sf:SFCValueAxisY2NumberFormatProperty><sf:number-format-ref sfa:IDREF="F1"/></sf:SFCValueAxisY2NumberFormatProperty>
          <sf:SFCValueAxisLogarithmicProperty><sf:number sfa:number="0" sfa:type="c"/></sf:SFCValueAxisLogarithmicProperty>
          <sf:SFCShowPieLabelAsPercentageProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCShowPieLabelAsPercentageProperty>
          <sf:SFCNumberOfDefinedSeriesStylesProperty><sf:number sfa:number="1" sfa:type="i"/></sf:SFCNumberOfDefinedSeriesStylesProperty>
          <sf:Series_0><sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
            <sf:SFC2DLineStrokeProperty>{STROKE}</sf:SFC2DLineStrokeProperty>
            <sf:SFC2DLineDataPointSymbolProperty><sf:number sfa:number="1" sfa:type="i"/></sf:SFC2DLineDataPointSymbolProperty>
            <sf:SFC2DLineDataPointFillProperty><sf:color sfa:w="1" sfa:a="1"/></sf:SFC2DLineDataPointFillProperty>
            <sf:SFC2DLineDataPointStrokeProperty>{STROKE}</sf:SFC2DLineDataPointStrokeProperty>
            <sf:SFC2DAreaDataPointSymbolProperty><sf:number sfa:number="0" sfa:type="i"/></sf:SFC2DAreaDataPointSymbolProperty>
            <sf:SFC2DScatterDataPointSymbolProperty><sf:number sfa:number="7" sfa:type="i"/></sf:SFC2DScatterDataPointSymbolProperty>
            <sf:SFC2DScatterDataPointSymbolSizeProperty><sf:number sfa:number="10" sfa:type="i"/></sf:SFC2DScatterDataPointSymbolSizeProperty>
            <sf:SFC2DScatterDataPointStrokeProperty><sf:stroke sf:width="2"><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DScatterDataPointStrokeProperty>
            <sf:SFC2DMixedLineDataPointSymbolProperty><sf:number sfa:number="6" sfa:type="i"/></sf:SFC2DMixedLineDataPointSymbolProperty>
            <sf:SFC2DMixedLineUseStrokeColorForDataPointFillProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFC2DMixedLineUseStrokeColorForDataPointFillProperty>
            <sf:SFC2DMixedLineStrokeProperty>{STROKE}</sf:SFC2DMixedLineStrokeProperty>
            <sf:SFCSeriesValueLabelNumberFormatProperty><sf:number-format sf:format-type="1" sf:format-string="¤#,##0.00;-¤#,##0.00" sf:format-decimal-places="2" sf:format-currency-code="USD" sf:format-show-thousands-separator="true"/></sf:SFCSeriesValueLabelNumberFormatProperty>
            <sf:SFCSeriesValueLabelPieNumberFormatProperty>{percent}</sf:SFCSeriesValueLabelPieNumberFormatProperty>
          </sf:property-map></sf:chart-series-style></sf:Series_0>
        </sf:property-map></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:chart-info sf:chart-type="{kind}"><sf:geometry><sf:size sfa:w="825" sfa:h="491"/><sf:position sfa:x="99" sfa:y="176"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="CD"/></sf:style>
        <sf:chart-model sf:chart-direction="{direction}"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="1" sfa:type="f"/><sf:number sfa:number="2" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="3" sfa:type="f"/><sf:number sfa:number="4" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="5" sfa:type="f"/><sf:number sfa:number="6" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="7" sfa:type="f"/><sf:number sfa:number="8" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/><sf:string sfa:string="2008"/><sf:string sfa:string="2009"/><sf:string sfa:string="2010"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="Region 1"/><sf:string sfa:string="Region 2"/></sf:chart-row_names>
        </sf:chart-model></sf:chart-info>
        </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"##
    );
    let xml = edit(xml);
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].charts[0].clone()
}

#[test]
fn line_series_read_their_symbol_and_its_paint() {
    let line = chart(13, 0);
    let symbol = line.series[0]
        .symbol
        .clone()
        .expect("symbol 1 of the line series");
    assert_eq!(symbol.code, 1);
    assert_eq!(symbol.size, None, "line charts store no symbol size");
    assert_eq!(symbol.stroke.map(|s| s.width), Some(6.0));
    assert_eq!(
        symbol.fill.map(|c| (c.red, c.green, c.blue)),
        Some((1.0, 1.0, 1.0))
    );
    // The theme defines one series style: the second series takes it again.
    assert_eq!(line.series[1].symbol.as_ref().map(|s| s.code), Some(1));
}

#[test]
fn symbol_0_is_no_symbol_and_columns_have_none() {
    assert_eq!(chart(11, 0).series[0].symbol, None, "areas: symbol 0");
    assert_eq!(chart(2, 0).series[0].symbol, None, "columns have no symbol");
}

#[test]
fn scatter_symbols_have_a_size_and_mixed_lines_their_own_copy() {
    let scatter = chart(21, 1);
    let symbol = scatter.series[0].symbol.clone().unwrap();
    assert_eq!((symbol.code, symbol.size), (7, Some(10.0)));
    assert_eq!(symbol.stroke.map(|s| s.width), Some(2.0));
    let mixed = chart(23, 0);
    assert_eq!(mixed.series_kind(0), ChartKind::Column, "no model bag: columns");
    assert_eq!(
        mixed.series[0].symbol, None,
        "a column series of a mixed chart has none"
    );
}

#[test]
fn a_mixed_line_takes_the_mixed_symbol_filled_with_its_stroke_colour() {
    let bag = r#"<sf:model-property-bag><sfa:pair><sfa:key sfa:string="SFCChartModelSeriesStorageKey"/><sfa:value>
      <sfa:mutable-dictionary>
        <sfa:pair><sfa:key sfa:string="SFC2DMixedChartSeriesTypeProperty"/><sfa:value sfa:number="0" sfa:type="i"/></sfa:pair>
      </sfa:mutable-dictionary></sfa:value></sfa:pair></sf:model-property-bag></sf:chart-model>"#;
    let mixed = chart_with(23, 0, &|xml: String| xml.replace("</sf:chart-model>", bag));
    assert_eq!(mixed.series_kind(0), ChartKind::Line);
    let symbol = mixed.series[0].symbol.clone().unwrap();
    assert_eq!(symbol.code, 6);
    assert_eq!(
        symbol.fill.map(|c| (c.red, c.green, c.blue)),
        Some((0.0, 0.0, 1.0)),
        "UseStrokeColorForDataPointFill"
    );
}

#[test]
fn scatter_series_are_named_after_their_pair_index() {
    // Keynote's own picture of dir 5 slide 17's chart names the pairs (2007, 2008) and
    // (2009, 2010) "2007" and "2008".
    let scatter = chart(21, 1);
    let names: Vec<&str> = scatter.series.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["2007", "2008"]);
    assert_eq!(scatter.series[1].x_values, [Some(5.0), Some(6.0)]);
    assert_eq!(scatter.series[1].values, [Some(7.0), Some(8.0)]);
}

#[test]
fn number_formats_of_the_axes_value_labels_and_pie_labels() {
    let column = chart(2, 0);
    let axis = column.value_axis.format.clone().expect("the value axis format");
    assert_eq!(axis.pattern, "#,##0.###;-#,##0.###");
    assert_eq!((axis.kind, axis.decimals, axis.thousands), (0, None, false));
    assert_eq!(
        column.value_axis.second_format,
        Some(axis),
        "Y2 refers to the same format"
    );
    let label: NumberFormat = column.series[0].label_format.clone().unwrap();
    assert_eq!((label.kind, label.decimals, label.thousands), (1, Some(2), true));
    assert_eq!(label.currency.as_deref(), Some("USD"));
    let pie = chart(1, 0);
    let percent = pie.series[0].label_format.clone().unwrap();
    assert_eq!(
        (percent.kind, percent.pattern.as_str()),
        (2, "#,##0\u{a0}%;-#,##0\u{a0}%")
    );
}
