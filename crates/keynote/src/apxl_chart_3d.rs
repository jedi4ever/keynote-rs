//! 3D settings of Keynote 2-5 charts (facts: `docs/format/charts.md`): the chart style's
//! `SFC3D*` properties and each series' 3D fill (`sf:texture-fill`), whose enabled layer
//! names a texture picture.

use crate::apxl_drawables::Context;
use crate::apxl_styles::{lookup, number};
use crate::chart::{Chart, ChartKind};
use crate::chart_texture::texture_color;
use crate::xml_tree::Element;
use crate::{ChartView, Color};

/// Fills the view and the series materials of a 3D `chart` from its style.
pub(crate) fn apply(context: &Context<'_, '_>, info: &Element, chart: &mut Chart) {
    if !chart.three_d {
        return;
    }
    let mut view = ChartView {
        perspective: info
            .attribute("chart-perspectivemultiplier")
            .and_then(|p| p.parse().ok()),
        ..ChartView::default()
    };
    let styles = context.styles;
    let Some(style) = info
        .child("style")
        .and_then(|s| s.elements().next())
        .map(|s| styles.resolve(s))
    else {
        chart.view = Some(view);
        return;
    };
    let chain = styles.chain(style.attribute("ID"), None);
    if let Some((x, y, _)) = lookup(&chain, "SFC3DChartRotationProperty", vector) {
        view.rotation = (x, y);
    }
    let kind = kind_name(chart.kind);
    view.scale = lookup(&chain, &format!("SFC3D{kind}ChartScaleProperty"), vector);
    view.depth_gap = lookup(&chain, "SFC3DInterSetDepthGapProperty", number).unwrap_or(view.depth_gap);
    let shape = lookup(&chain, "SFC3DBarShapeProperty", number).filter(|s| (0.0..=16.0).contains(s));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a small stored code
    let bar_shape = shape.map_or(0, |s| s as u32);
    view.bar_shape = bar_shape;
    view.lighting = lookup(&chain, &format!("SFC3D{kind}LightingPackageProperty"), |v| {
        v.attribute("string").map(str::to_owned)
    })
    .or_else(|| {
        lookup(&chain, "SFC3DLightingPackageProperty", |v| {
            v.attribute("string").map(str::to_owned)
        })
    });
    chart.view = Some(view);
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let defined = lookup(&chain, "SFCNumberOfDefinedSeriesStylesProperty", number)
        .filter(|n| (1.0..=1000.0).contains(n))
        .map(|n| n as usize);
    let fill_name = format!("SFC3D{kind}FillProperty");
    for (index, series) in chart.series.iter_mut().enumerate() {
        let slot = defined.map_or(index, |n| index % n);
        let Some(series_style) = lookup(&chain, &format!("Series_{slot}"), |v| Some(styles.resolve(v)))
        else {
            continue;
        };
        let series_chain = styles.chain(series_style.attribute("ID"), None);
        series.material = lookup(&series_chain, &fill_name, |v| {
            material(context, styles.resolve(v))
        });
    }
}

/// The kind's part of the property names (`SFC3DColumnFillProperty`, ...).
fn kind_name(kind: ChartKind) -> &'static str {
    match kind {
        ChartKind::Bar => "Bar",
        ChartKind::Line => "Line",
        ChartKind::Area => "Area",
        ChartKind::Pie => "Pie",
        _ => "Column",
    }
}

/// `sf:vector3d` with `sf:x`, `sf:y`, `sf:z`.
fn vector(value: &Element) -> Option<(f64, f64, f64)> {
    let axis = |name: &str| {
        value
            .attribute(name)?
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    };
    Some((axis("x")?, axis("y")?, axis("z")?))
}

/// The value of dictionary entry `key` (an `sfa:pair` with `sfa:key sfa:string` and `sfa:value`).
fn entry<'e>(dictionary: &'e Element, key: &str) -> Option<&'e Element> {
    dictionary
        .elements()
        .find(|pair| pair.child("key").and_then(|k| k.attribute("string")) == Some(key))?
        .elements()
        .find(|e| e.name == "value" || e.name == "value-ref")
}

/// A texture package's colour: its first enabled layer's picture colour times the base
/// diffuse colour.
fn material(context: &Context<'_, '_>, fill: &Element) -> Option<Color> {
    let dictionary = fill.child("dictionary")?;
    let layers = entry(dictionary, "SFCTextureLayersArrayKey")?;
    let picture = layers.elements().find_map(|layer| {
        let enabled = entry(layer, "SFCTextureLayerEnabledKey").and_then(number)?;
        let data = entry(layer, "SFCTextureLayerDataKey")?;
        let data = match data.attribute("IDREF") {
            Some(id) => context.ids.get(id)?,
            None => data,
        };
        (enabled != 0.0).then(|| data.attribute("path")).flatten()
    })?;
    let color = texture_color(picture)?;
    let diffuse = |key: &str| {
        entry(dictionary, key)
            .and_then(number)
            .filter(|d| (0.0..=1.0).contains(d))
            .unwrap_or(1.0)
    };
    Some(Color {
        red: color.red * diffuse("SFCTextureBaseDiffuseRedKey"),
        green: color.green * diffuse("SFCTextureBaseDiffuseGreenKey"),
        blue: color.blue * diffuse("SFCTextureBaseDiffuseBlueKey"),
        alpha: 1.0,
        space: crate::ColorSpace::Srgb,
    })
}
