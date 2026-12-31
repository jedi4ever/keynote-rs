use iwork_testkit::zip_package;
use keynote::{open_bytes, Chart, ChartKind, Color, Fill, Frame};

/// A Keynote 5 deck: a theme stylesheet with the default chart style and two series
/// styles, and one slide holding `drawables`.
fn deck(drawables: &str, extra_entries: &[(&str, &[u8])]) -> Vec<u8> {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFCValueAxisNumberOfStepsProperty><sf:number sfa:number="4" sfa:type="i"/></sf:SFCValueAxisNumberOfStepsProperty>
          <sf:SFCValueAxisMaximumValueProperty><sf:null/></sf:SFCValueAxisMaximumValueProperty>
          <sf:SFC2DShowValueDirectionGridLinesProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFC2DShowValueDirectionGridLinesProperty>
          <sf:SFC2DValueDirectionGridLineStrokeProperty><sf:stroke sf:width="1"><sf:color sfa:w="0.5" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DValueDirectionGridLineStrokeProperty>
          <sf:SFC2DShowBottomBorderProperty><sf:number sfa:number="0" sfa:type="c"/></sf:SFC2DShowBottomBorderProperty>
          <sf:SFCInterSetGapProperty><sf:number sfa:number="40" sfa:type="f"/></sf:SFCInterSetGapProperty>
          <sf:SFCNumberOfDefinedSeriesStylesProperty><sf:number sfa:number="2" sfa:type="i"/></sf:SFCNumberOfDefinedSeriesStylesProperty>
          <sf:Series_0><sf:chart-series-style-ref sfa:IDREF="S0"/></sf:Series_0>
          <sf:Series_1><sf:chart-series-style-ref sfa:IDREF="S1"/></sf:Series_1>
        </sf:property-map></sf:chart-style>
        <sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
          <sf:SFC2DColumnFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DColumnFillProperty>
          <sf:SFC2DPieFillProperty><sf:textured-fill sf:technique="tile"><sf:filtered-image><sf:unfiltered><sf:size sfa:w="300" sfa:h="300"/><sf:data sf:path="theme-files/tile.jpg"/></sf:unfiltered></sf:filtered-image></sf:textured-fill></sf:SFC2DPieFillProperty>
          <sf:SFC2DLineStrokeProperty><sf:stroke sf:width="6"><sf:color sfa:r="0" sfa:g="0" sfa:b="1" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DLineStrokeProperty>
          <sf:SFCPieShowValueLabelProperty><sf:number sfa:number="1" sfa:type="c"/></sf:SFCPieShowValueLabelProperty>
        </sf:property-map></sf:chart-series-style>
        <sf:chart-series-style sfa:ID="S1" sf:ident="Series_1"><sf:property-map>
          <sf:SFC2DColumnFillProperty><sf:color sfa:r="0" sfa:g="1" sfa:b="0" sfa:a="1"/></sf:SFC2DColumnFillProperty>
          <sf:SFC2DPieFillProperty><sf:textured-fill sf:technique="tile"><sf:filtered-image><sf:unfiltered><sf:data sf:path="Charts/Fills/missing.jpg"/></sf:unfiltered></sf:filtered-image></sf:textured-fill></sf:SFC2DPieFillProperty>
          <sf:SFC2DLineStrokeProperty><sf:stroke sf:width="6"><sf:color sfa:r="0.5" sfa:g="0.25" sfa:b="0" sfa:a="1"/><sf:pattern sf:type="solid"/></sf:stroke></sf:SFC2DLineStrokeProperty>
        </sf:property-map></sf:chart-series-style>
        <sf:chart-style sfa:ID="C1" sf:parent-ident="chart-style-default"><sf:property-map/></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>{drawables}</sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let mut entries: Vec<(&str, &[u8])> = vec![("index.apxl", xml.as_bytes())];
    entries.extend_from_slice(extra_entries);
    zip_package(&entries, false)
}

/// A `chart-info` of `kind` with two rows (Region 1, 2) and three columns (2007-2009);
/// `chart-data` holds one array per column, one number per row.
fn chart_info(kind: u32, direction: u32) -> String {
    format!(
        r#"<sf:chart-info sf:chart-type="{kind}"><sf:geometry><sf:size sfa:w="825" sfa:h="491"/><sf:position sfa:x="99" sfa:y="176"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="C1"/></sf:style>
        <sf:chart-model sf:chart-direction="{direction}"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="17" sfa:type="f"/><sf:number sfa:number="55" sfa:type="f"/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="26" sfa:type="f"/><sf:null/></sf:mutable-array>
          <sf:mutable-array><sf:number sfa:number="53" sfa:type="f"/><sf:number sfa:number="70" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/><sf:string sfa:string="2008"/><sf:string sfa:string="2009"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="Region 1"/><sf:string sfa:string="Region 2"/></sf:chart-row_names>
        </sf:chart-model>
        <sf:chart-legendInfo><sf:geometry><sf:size sfa:w="825" sfa:h="31"/><sf:position sfa:x="99" sfa:y="99"/></sf:geometry></sf:chart-legendInfo>
        </sf:chart-info>"#
    )
}

fn only_chart(bytes: Vec<u8>) -> Chart {
    let deck = open_bytes(bytes).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(slide.charts.len(), 1);
    slide.charts[0].clone()
}

fn rgb(red: f64, green: f64, blue: f64) -> Color {
    Color {
        red,
        green,
        blue,
        alpha: 1.0,
        ..Color::default()
    }
}

#[test]
fn keynote_5_column_chart_reads_its_grid_by_row_and_its_theme_series_styles() {
    let chart = only_chart(deck(&chart_info(2, 0), &[]));
    assert_eq!(
        (chart.kind, chart.stacked, chart.three_d),
        (ChartKind::Column, false, false)
    );
    assert_eq!(
        chart.frame,
        Some(Frame {
            x: 99.0,
            y: 176.0,
            width: 825.0,
            height: 491.0
        })
    );
    assert_eq!(
        chart.legend,
        Some(Frame {
            x: 99.0,
            y: 99.0,
            width: 825.0,
            height: 31.0
        })
    );
    assert_eq!(chart.categories, ["2007", "2008", "2009"]);
    let names: Vec<&str> = chart.series.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Region 1", "Region 2"]);
    assert_eq!(chart.series[0].values, [Some(17.0), Some(26.0), Some(53.0)]);
    assert_eq!(
        chart.series[1].values,
        [Some(55.0), None, Some(70.0)],
        "sf:null is an empty cell"
    );
    assert_eq!(chart.series[0].fill, Some(Fill::Color(rgb(1.0, 0.0, 0.0))));
    assert_eq!(chart.series[1].fill, Some(Fill::Color(rgb(0.0, 1.0, 0.0))));
    assert_eq!(chart.series[0].color, Some(rgb(0.0, 0.0, 1.0)), "the line colour");
    assert_eq!(chart.value_axis.steps, Some(4));
    assert_eq!(chart.value_axis.max, None, "sf:null leaves the maximum automatic");
    assert_eq!(
        chart.style.gridlines.as_ref().map(|s| s.color),
        Some(rgb(0.5, 0.5, 0.5))
    );
    assert_eq!(chart.style.axis_line, None);
    assert_eq!(chart.style.group_gap, Some(40.0));
}

#[test]
fn keynote_5_kind_codes_and_series_by_column() {
    let stacked_bar = only_chart(deck(&chart_info(5, 0), &[]));
    assert_eq!((stacked_bar.kind, stacked_bar.stacked), (ChartKind::Bar, true));
    let three_d_area = only_chart(deck(&chart_info(15, 0), &[]));
    assert_eq!((three_d_area.kind, three_d_area.three_d), (ChartKind::Area, true));
    // Direction 1: the columns are the series (a pie of three wedges).
    let pie = only_chart(deck(&chart_info(1, 1), &[]));
    assert_eq!(pie.kind, ChartKind::Pie);
    assert_eq!(pie.categories, ["Region 1", "Region 2"]);
    assert_eq!(pie.series.len(), 3);
    assert_eq!(pie.series[0].name, "2007");
    assert_eq!(pie.series[0].values, [Some(17.0), Some(55.0)]);
    assert!(pie.series[0].value_labels);
    assert!(!pie.series[1].value_labels);
    assert_eq!(
        only_chart(deck(&chart_info(99, 0), &[])).kind,
        ChartKind::Other(99)
    );
}

#[test]
fn a_theme_picture_missing_from_the_file_paints_with_the_series_line_colour() {
    let chart = only_chart(deck(&chart_info(1, 0), &[("theme-files/tile.jpg", b"jpeg")]));
    match &chart.series[0].fill {
        Some(Fill::Image { entry, .. }) => assert_eq!(entry.as_deref(), Some("theme-files/tile.jpg")),
        other => panic!("expected the stored picture, got {other:?}"),
    }
    assert_eq!(chart.series[1].fill, Some(Fill::Color(rgb(0.5, 0.25, 0.0))));
}

#[test]
fn scatter_charts_pair_their_series_as_x_and_y() {
    // Direction 1: columns are series, taken two at a time: (2007 x, 2008 y); 2009 is unpaired.
    let chart = only_chart(deck(&chart_info(21, 1), &[]));
    assert_eq!(chart.kind, ChartKind::Scatter);
    assert_eq!(chart.series.len(), 1);
    assert_eq!(chart.series[0].name, "2007");
    assert_eq!(chart.series[0].x_values, [Some(17.0), Some(55.0)]);
    assert_eq!(chart.series[0].values, [Some(26.0), None]);
}

#[test]
fn mixed_and_two_axis_charts_read_each_series_kind_and_axis_from_the_model_bag() {
    let bag = r#"<sf:model-property-bag><sfa:pair><sfa:key sfa:string="SFCChartModelSeriesStorageKey"/><sfa:value>
      <sfa:mutable-dictionary>
        <sfa:pair><sfa:key sfa:string="SFC2DMixedChartSeriesTypeProperty"/><sfa:value sfa:number="0" sfa:type="i"/></sfa:pair>
        <sfa:pair><sfa:key sfa:string="SFC2DPlotSeriesOnYAxisProperty"/><sfa:value sfa:number="1" sfa:type="i"/></sfa:pair>
      </sfa:mutable-dictionary>
      <sfa:mutable-dictionary>
        <sfa:pair><sfa:key sfa:string="SFC2DMixedChartSeriesTypeProperty"/><sfa:value sfa:number="2" sfa:type="i"/></sfa:pair>
        <sfa:pair><sfa:key sfa:string="SFC2DPlotSeriesOnYAxisProperty"/><sfa:value sfa:number="2" sfa:type="i"/></sfa:pair>
      </sfa:mutable-dictionary></sfa:value></sfa:pair></sf:model-property-bag></sf:chart-model>"#;
    let mixed = only_chart(deck(&chart_info(23, 0).replace("</sf:chart-model>", bag), &[]));
    assert_eq!(mixed.kind, ChartKind::Mixed);
    assert_eq!(mixed.series_kind(0), ChartKind::Line);
    assert_eq!(mixed.series_kind(1), ChartKind::Column);
    assert!(!mixed.value_axis.two_axes);
    let two_axes = only_chart(deck(&chart_info(24, 0).replace("</sf:chart-model>", bag), &[]));
    assert_eq!(two_axes.kind, ChartKind::Mixed);
    assert!(two_axes.value_axis.two_axes);
    assert!(!two_axes.series[0].second_axis);
    assert!(two_axes.series[1].second_axis);
}
