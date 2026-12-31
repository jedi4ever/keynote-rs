//! 3D charts (Keynote 2-5): the stored viewing angles, scene scale, depth gap, bar shape
//! and lighting, and the colour of each series' 3D material.

use iwork_testkit::zip_package;
use keynote::{open_bytes, Chart, ChartView, Color};

/// A texture package whose one enabled layer is the picture `path`, with base diffuse `d`.
fn texture(path: &str, d: f64) -> String {
    let pair = |key: &str, value: &str| {
        format!(r#"<sfa:pair><sfa:key sfa:string="{key}"/><sfa:value {value}/></sfa:pair>"#)
    };
    let number = |n: f64| format!(r#"sfa:number="{n}" sfa:type="f""#);
    format!(
        r#"<sf:texture-fill><sf:dictionary>{}{}{}<sfa:pair><sfa:key sfa:string="SFCTextureLayersArrayKey"/><sfa:value>
        <sfa:mutable-dictionary>{}{}</sfa:mutable-dictionary>
        <sfa:mutable-dictionary>{}</sfa:mutable-dictionary>
        </sfa:value></sfa:pair></sf:dictionary></sf:texture-fill>"#,
        pair("SFCTextureBaseDiffuseRedKey", &number(d)),
        pair("SFCTextureBaseDiffuseGreenKey", &number(d)),
        pair("SFCTextureBaseDiffuseBlueKey", &number(d)),
        pair("SFCTextureLayerDataKey", &format!(r#"sf:path="{path}""#)),
        pair("SFCTextureLayerEnabledKey", &number(1.0)),
        pair("SFCTextureLayerEnabledKey", &number(0.0)),
    )
}

/// A Keynote 5 deck with one chart of `kind`; the theme's default chart style holds the
/// 3D settings, `chart_props` go into the chart's own style.
fn deck(kind: &str, chart_props: &str) -> Chart {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFC3DChartRotationProperty><sf:vector3d sf:x="18.5" sf:y="-18.125" sf:z="0"/></sf:SFC3DChartRotationProperty>
          <sf:SFC3DColumnChartScaleProperty><sf:vector3d sf:x="2.36" sf:y="2.45" sf:z="1"/></sf:SFC3DColumnChartScaleProperty>
          <sf:SFC3DInterSetDepthGapProperty><sf:number sfa:number="1" sfa:type="f"/></sf:SFC3DInterSetDepthGapProperty>
          <sf:SFC3DBarShapeProperty><sf:number sfa:number="0" sfa:type="i"/></sf:SFC3DBarShapeProperty>
          <sf:SFC3DColumnLightingPackageProperty><sf:string sfa:string="Soft Light"/></sf:SFC3DColumnLightingPackageProperty>
          <sf:SFCNumberOfDefinedSeriesStylesProperty><sf:number sfa:number="2" sfa:type="i"/></sf:SFCNumberOfDefinedSeriesStylesProperty>
          <sf:Series_0><sf:chart-series-style-ref sfa:IDREF="S0"/></sf:Series_0>
          <sf:Series_1><sf:chart-series-style-ref sfa:IDREF="S1"/></sf:Series_1>
        </sf:property-map></sf:chart-style>
        <sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
          <sf:SFC3DColumnFillProperty>{marble}</sf:SFC3DColumnFillProperty>
        </sf:property-map></sf:chart-series-style>
        <sf:chart-series-style sfa:ID="S1" sf:ident="Series_1"><sf:property-map>
          <sf:SFC3DColumnFillProperty>{unknown}</sf:SFC3DColumnFillProperty>
        </sf:property-map></sf:chart-series-style>
        <sf:chart-style sfa:ID="C1" sf:parent-ident="chart-style-default"><sf:property-map>{chart_props}</sf:property-map></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:chart-info {kind}><sf:geometry><sf:size sfa:w="400" sfa:h="300"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="C1"/></sf:style>
        <sf:chart-model sf:chart-direction="0"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="10" sfa:type="f"/><sf:number sfa:number="30" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="North"/><sf:string sfa:string="South"/></sf:chart-row_names>
        </sf:chart-model></sf:chart-info>
        </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#,
        marble = texture(
            "Charts/Fills/Textures/Marble.sfctex/stone_marble_barA_grad_hi-Layer0Image.jpg",
            0.9
        ),
        unknown = texture("theme-files/somebody_else.jpg", 1.0),
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    deck.slides()[0].charts[0].clone()
}

#[test]
fn a_3d_column_chart_reads_the_stored_view() {
    let chart = deck(r#"sf:chart-type="7" sf:chart-perspectivemultiplier="1.15""#, "");
    assert!(chart.three_d);
    let view = chart.view.expect("a 3D chart has a view");
    assert_eq!(view.rotation, (18.5, -18.125));
    assert_eq!(view.scale, Some((2.36, 2.45, 1.0)), "the column chart's scale");
    assert_eq!(view.depth_gap, 1.0);
    assert_eq!(view.bar_shape, 0);
    assert_eq!(view.lighting.as_deref(), Some("Soft Light"));
    assert_eq!(view.perspective, Some(1.15));
}

#[test]
fn the_charts_own_style_overrides_the_theme_view() {
    let own = r#"<sf:SFC3DColumnChartScaleProperty><sf:vector3d sf:x="1.5" sf:y="1.75" sf:z="0.625"/></sf:SFC3DColumnChartScaleProperty>
        <sf:SFC3DChartRotationProperty><sf:vector3d sf:x="30" sf:y="10" sf:z="0"/></sf:SFC3DChartRotationProperty>"#;
    let view = deck(r#"sf:chart-type="7""#, own).view.unwrap();
    assert_eq!(view.scale, Some((1.5, 1.75, 0.625)));
    assert_eq!(view.rotation, (30.0, 10.0));
}

#[test]
fn a_2d_chart_has_no_view_and_keynote_2_marks_3d_with_the_multiplier() {
    let flat = deck(r#"sf:chart-type="2""#, "");
    assert_eq!((flat.three_d, flat.view), (false, None));
    assert_eq!(
        flat.series[0].material, None,
        "2D charts keep their 2D paint only"
    );
    let keynote_2 = deck(r#"sf:chart-type="2" sf:chart-perspectivemultiplier="1.15""#, "");
    assert!(keynote_2.view.is_some());
}

#[test]
fn a_3d_series_takes_the_colour_of_its_known_texture_times_its_diffuse_colour() {
    let chart = deck(r#"sf:chart-type="7""#, "");
    // stone_marble_barA_grad: mean colour (40, 65, 69) of the picture, times diffuse 0.9.
    let Color { red, green, blue, .. } = chart.series[0].material.expect("a known texture");
    let close = |a: f64, b: f64| (a - b).abs() < 0.002;
    assert!(
        close(red, 40.0 / 255.0 * 0.9) && close(green, 65.0 / 255.0 * 0.9) && close(blue, 69.0 / 255.0 * 0.9)
    );
    assert_eq!(
        chart.series[1].material, None,
        "an unknown picture keeps the 2D paint"
    );
}

#[test]
fn view_defaults_are_keynote_5s_theme_values() {
    let view = ChartView::default();
    assert_eq!(view.rotation, (18.5, -18.125));
    assert_eq!((view.scale, view.depth_gap, view.bar_shape), (None, 1.0, 0));
}
