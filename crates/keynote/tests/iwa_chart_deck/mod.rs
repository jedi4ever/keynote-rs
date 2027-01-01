//! A Keynote 6+ deck with one chart (type 5021) and the styles and non-styles it names,
//! built field by field (facts: `docs/format/charts.md`, Keynote 6+ section).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};

pub fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(x: f32, y: f32) -> ProtoWriter {
    let mut p = ProtoWriter::new();
    p.fixed32(1, x.to_bits()).fixed32(2, y.to_bits());
    p
}

/// A colour `{1: model, 3 r, 4 g, 5 b, 6 a}`.
pub fn color(r: f32, g: f32, b: f32) -> ProtoWriter {
    let mut c = ProtoWriter::new();
    c.varint(1, 1)
        .fixed32(3, r.to_bits())
        .fixed32(4, g.to_bits())
        .fixed32(5, b.to_bits())
        .fixed32(6, 1f32.to_bits());
    c
}

/// A solid stroke `{1: colour, 2: width, 6: {1: 1 solid}}`.
pub fn stroke(grey: f32, width: f32) -> ProtoWriter {
    let mut s = ProtoWriter::new();
    s.message(1, &color(grey, grey, grey))
        .fixed32(2, width.to_bits())
        .message(6, ProtoWriter::new().varint(1, 1));
    s
}

/// A double wrapped as `{1: double}` (axis minimum and maximum).
pub fn number(value: f64) -> ProtoWriter {
    let mut n = ProtoWriter::new();
    n.fixed64(1, value.to_bits());
    n
}

/// What the chart holds; every bag is the style's or non-style's extension field 10000.
#[derive(Default)]
pub struct Spec {
    pub kind: u64,
    /// Series (rows) of values over the columns `April`, `May`, `June`.
    pub rows: Vec<Vec<f64>>,
    pub non_style: ProtoWriter,
    pub value_style: ProtoWriter,
    pub value_theme: ProtoWriter,
    pub value_non_style: ProtoWriter,
    pub category_style: ProtoWriter,
    pub category_theme: ProtoWriter,
    pub series_non_style: Option<ProtoWriter>,
    pub series_style: ProtoWriter,
    pub series_theme: ProtoWriter,
    /// The chart's own paragraph styles (chart field 20): size and grey level.
    pub paragraphs: Vec<(f32, f32)>,
    /// The theme's paragraph styles (preset field 6).
    pub theme_paragraphs: Vec<(f32, f32)>,
    /// Legend frame (origin relative to the chart's centre, size); a default when `None`.
    pub legend: Option<(f32, f32, f32, f32)>,
}

fn styled(parent: Option<u64>, bag: &ProtoWriter) -> ProtoWriter {
    let mut style = ProtoWriter::new();
    if let Some(p) = parent {
        style.message(1, ProtoWriter::new().message(3, &reference(p)));
    }
    style.message(10000, bag);
    style
}

fn paragraph(size: f32, grey: f32) -> ProtoWriter {
    let mut chars = ProtoWriter::new();
    chars
        .fixed32(3, size.to_bits())
        .message(7, &color(grey, grey, grey));
    let mut p = ProtoWriter::new();
    p.message(11, &chars);
    p
}

/// Chart 20 on one slide; styles 50-58, preset 60, paragraph styles from 70 (theme) and
/// 80 (chart).
pub fn deck(spec: &Spec) -> Vec<u8> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    let slides = ProtoWriter::new().message(2, &reference(3)).clone();
    add(2, 2, ProtoWriter::new().message(3, &slides));
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut grid = ProtoWriter::new();
    for (i, _) in spec.rows.iter().enumerate() {
        grid.string(1, &format!("Series {i}"));
    }
    grid.string(2, "April").string(2, "May").string(2, "June");
    for row in &spec.rows {
        let mut r = ProtoWriter::new();
        for v in row {
            r.message(1, &number(*v));
        }
        grid.message(3, &r);
    }
    let mut legend = ProtoWriter::new();
    let (lx, ly, lw, lh) = spec.legend.unwrap_or((0.0, -40.0, 300.0, 20.0));
    legend.message(1, &pair(lx, ly)).message(2, &pair(lw, lh));
    let mut chart = ProtoWriter::new();
    chart
        .varint(1, spec.kind)
        .message(3, &legend)
        .message(4, &reference(60));
    chart.varint(5, 1).message(7, &grid).message(10, &reference(40));
    chart.message(13, &reference(50)).message(14, &reference(52));
    // The second value axis' style and non-style come after the first's.
    chart.message(13, &reference(59)).message(14, &reference(61));
    chart.message(15, &reference(53)).message(17, &reference(58));
    let entry = ProtoWriter::new().varint(1, 0).message(2, &reference(57)).clone();
    chart.message(18, ProtoWriter::new().varint(1, 1).message(2, &entry));
    if spec.series_non_style.is_some() {
        let entry = ProtoWriter::new().varint(1, 0).message(2, &reference(56)).clone();
        chart.message(19, ProtoWriter::new().varint(1, 1).message(2, &entry));
    }
    for i in 0..spec.paragraphs.len() {
        chart.message(20, &reference(80 + i as u64));
    }
    let drawable = ProtoWriter::new()
        .message(
            1,
            ProtoWriter::new()
                .message(1, &pair(100.0, 200.0))
                .message(2, &pair(300.0, 150.0)),
        )
        .clone();
    add(
        20,
        5021,
        ProtoWriter::new().message(1, &drawable).message(10000, &chart),
    );
    add(40, 5023, ProtoWriter::new().message(10000, &spec.non_style));
    add(50, 5026, &styled(Some(51), &spec.value_style));
    add(51, 5026, &styled(None, &spec.value_theme));
    add(52, 5027, ProtoWriter::new().message(10000, &spec.value_non_style));
    add(53, 5026, &styled(Some(54), &spec.category_style));
    add(54, 5026, &styled(None, &spec.category_theme));
    if let Some(bag) = &spec.series_non_style {
        add(56, 5029, ProtoWriter::new().message(10000, bag));
    }
    add(57, 5028, &styled(Some(58), &spec.series_style));
    add(58, 5028, &styled(None, &spec.series_theme));
    let second_axis = ProtoWriter::new()
        .varint(25, 0)
        .varint(28, 0)
        .varint(8, 0)
        .clone();
    add(59, 5026, &styled(None, &second_axis));
    let second_non_style = ProtoWriter::new().varint(5, 3).varint(11, 0).clone();
    add(61, 5027, ProtoWriter::new().message(10000, &second_non_style));
    let mut preset = ProtoWriter::new();
    preset.message(3, &reference(51)).message(4, &reference(54));
    for (i, (size, grey)) in spec.theme_paragraphs.iter().enumerate() {
        preset.message(6, &reference(70 + i as u64));
        add(70 + i as u64, 2022, &paragraph(*size, *grey));
    }
    add(60, 5020, &preset);
    for (i, (size, grey)) in spec.paragraphs.iter().enumerate() {
        add(80 + i as u64, 2022, &paragraph(*size, *grey));
    }
    zip_package(&[("Index/Document.iwa", &w.finish())], false)
}
