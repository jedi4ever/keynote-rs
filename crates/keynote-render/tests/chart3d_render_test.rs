//! 3D charts render as shaded SVG polygons; their 2D twins keep rectangles and paths.

use iwork_testkit::zip_package;
use keynote_render::prelude::*;

/// One slide with a chart of `kind` (Keynote 5 code): one series (red, 3D material from a
/// known marble picture) with one value of 10 on a 0-10 axis.
fn html(kind: u32) -> String {
    let xml = format!(
        r#"<key:presentation xmlns:key="k" xmlns:sf="s" xmlns:sfa="a"><key:theme-list><key:theme>
        <key:stylesheet sfa:ID="SS"><sf:styles>
        <sf:chart-style sfa:ID="CD" sf:ident="chart-style-default"><sf:property-map>
          <sf:SFCValueAxisNumberOfStepsProperty><sf:number sfa:number="2" sfa:type="i"/></sf:SFCValueAxisNumberOfStepsProperty>
          <sf:SFC3DChartRotationProperty><sf:vector3d sf:x="18.5" sf:y="-18.125" sf:z="0"/></sf:SFC3DChartRotationProperty>
          <sf:Series_0><sf:chart-series-style sfa:ID="S0" sf:ident="Series_0"><sf:property-map>
            <sf:SFC2DColumnFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DColumnFillProperty>
            <sf:SFC2DPieFillProperty><sf:color sfa:r="1" sfa:g="0" sfa:b="0" sfa:a="1"/></sf:SFC2DPieFillProperty>
          </sf:property-map></sf:chart-series-style></sf:Series_0>
        </sf:property-map></sf:chart-style>
        </sf:styles></key:stylesheet></key:theme></key:theme-list>
        <key:slide-list><key:slide><key:page><sf:layers><sf:layer><sf:drawables>
        <sf:chart-info sf:chart-type="{kind}"><sf:geometry><sf:size sfa:w="400" sfa:h="300"/><sf:position sfa:x="0" sfa:y="0"/></sf:geometry>
        <sf:style><sf:chart-style-ref sfa:IDREF="CD"/></sf:style>
        <sf:chart-model sf:chart-direction="0"><sf:chart-data>
          <sf:mutable-array><sf:number sfa:number="10" sfa:type="f"/></sf:mutable-array>
        </sf:chart-data>
        <sf:chart-column_names><sf:string sfa:string="2007"/></sf:chart-column_names>
        <sf:chart-row_names><sf:string sfa:string="North"/></sf:chart-row_names>
        </sf:chart-model></sf:chart-info>
        </sf:drawables></sf:layer></sf:layers></key:page></key:slide></key:slide-list></key:presentation>"#
    );
    let deck = open_bytes(zip_package(&[("index.apxl", xml.as_bytes())], false)).unwrap();
    keynote_render::slide_html(&deck, 0, &|e: &str| format!("media/{e}"))
}

fn polygons(html: &str) -> Vec<(&str, &str)> {
    html.split("<polygon points=\"")
        .skip(1)
        .filter_map(|rest| {
            let (points, rest) = rest.split_once('"')?;
            let fill = rest.strip_prefix(" fill=\"")?;
            Some((points, fill.split_once('"')?.0))
        })
        .collect()
}

#[test]
fn a_3d_column_is_three_shaded_faces_front_last() {
    let html = html(7);
    let faces = polygons(&html);
    assert_eq!(
        faces.len(),
        3,
        "top, right side and front of the one column: {html}"
    );
    let fills: Vec<&str> = faces.iter().map(|f| f.1).collect();
    // Front at the material colour (full red), top mixed towards white, side darker.
    assert_eq!(fills[2], "rgba(255,0,0,1)", "{fills:?}");
    assert!(
        fills.contains(&"rgba(178,0,0,1)")
            || fills
                .iter()
                .any(|f| f.starts_with("rgba(1") && f.ends_with(",0,0,1)")),
        "{fills:?}"
    );
    assert!(
        fills
            .iter()
            .any(|f| f.starts_with("rgba(255,") && *f != "rgba(255,0,0,1)"),
        "a lighter top: {fills:?}"
    );
    assert!(!html.contains("<rect x="), "no flat bars: {html}");
    // The front face is a quadrilateral whose bottom edge falls to the right (the right
    // end comes forward).
    let corners: Vec<(f64, f64)> = faces[2]
        .0
        .split(' ')
        .map(|p| {
            let (x, y) = p.split_once(',').unwrap();
            (x.parse().unwrap(), y.parse().unwrap())
        })
        .collect();
    assert_eq!(corners.len(), 4);
    assert!(
        corners[1].0 > corners[0].0 && corners[1].1 > corners[0].1,
        "{corners:?}"
    );
    assert!(
        html.contains(">2007</text>") && html.contains(">10</text>"),
        "labels stay: {html}"
    );
    assert!(
        html.contains("filter=\"url(#kn-3d-shadow)\""),
        "a soft floor shadow: {html}"
    );
}

#[test]
fn a_3d_pie_has_a_rim_and_the_2d_charts_stay_flat() {
    let pie = html(6);
    assert!(pie.contains("<ellipse"), "{pie}");
    assert!(pie.contains("<path d=\"M"), "the rim: {pie}");
    assert!(!html(2).contains("<polygon"), "2D columns stay rectangles");
    assert!(!html(1).contains("<ellipse"), "2D pies stay circles");
}
