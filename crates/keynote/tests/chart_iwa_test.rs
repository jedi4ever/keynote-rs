use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, ChartKind, Color, Fill, Frame, Layer};

fn reference(id: u64) -> ProtoWriter {
    let mut r = ProtoWriter::new();
    r.varint(1, id);
    r
}

fn pair(field_x: f32, field_y: f32) -> ProtoWriter {
    let mut p = ProtoWriter::new();
    p.fixed32(1, field_x.to_bits()).fixed32(2, field_y.to_bits());
    p
}

/// A drawable whose geometry is at (x, y) with size (w, h).
fn drawable(x: f32, y: f32, w: f32, h: f32) -> ProtoWriter {
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &pair(x, y)).message(2, &pair(w, h));
    let mut drawable = ProtoWriter::new();
    drawable.message(1, &geometry);
    drawable
}

/// A solid fill `{1: colour {1: model, 3 r, 4 g, 5 b, 6 a}}`.
fn fill(r: f32, g: f32, b: f32) -> ProtoWriter {
    let mut color = ProtoWriter::new();
    color
        .varint(1, 1)
        .fixed32(3, r.to_bits())
        .fixed32(4, g.to_bits())
        .fixed32(5, b.to_bits())
        .fixed32(6, 1f32.to_bits());
    let mut fill = ProtoWriter::new();
    fill.message(1, &color);
    fill
}

fn grid_row(values: &[Option<f64>]) -> ProtoWriter {
    let mut row = ProtoWriter::new();
    for value in values {
        let mut cell = ProtoWriter::new();
        if let Some(v) = value {
            cell.fixed64(1, v.to_bits());
        }
        row.message(1, &cell);
    }
    row
}

/// A deck with one slide holding chart 20 (type 5021) of `kind`: series 0 has a private
/// style (pie fill red) whose parent is theme style 31; series 1 uses theme style 32.
fn deck(kind: u64) -> Vec<u8> {
    let mut w = IwaWriter::new();
    let mut add = |id: u64, type_id: u32, payload: &ProtoWriter| {
        w.object(&ArchiveSpec {
            identifier: id,
            messages: vec![(type_id, payload.finish())],
            references: vec![],
        });
    };
    add(1, 1, ProtoWriter::new().message(2, &reference(2)));
    add(
        2,
        2,
        ProtoWriter::new().message(3, ProtoWriter::new().message(2, &reference(3))),
    );
    add(3, 4, ProtoWriter::new().message(2, &reference(10)));
    add(10, 5, ProtoWriter::new().message(7, &reference(20)));
    let mut grid = ProtoWriter::new();
    grid.string(1, "Region 1").string(1, "Region 2");
    grid.string(2, "April").string(2, "May");
    grid.message(3, &grid_row(&[Some(17.0), Some(26.0)]));
    grid.message(3, &grid_row(&[Some(55.0), None]));
    let mut legend = ProtoWriter::new();
    legend
        .message(1, &pair(-90.0, -80.0))
        .message(2, &pair(150.0, 12.0));
    let mut private = ProtoWriter::new();
    private
        .varint(1, 1)
        .message(2, ProtoWriter::new().varint(1, 0).message(2, &reference(30)));
    let mut chart = ProtoWriter::new();
    chart
        .varint(1, kind)
        .message(3, &legend)
        .varint(5, 1)
        .message(7, &grid)
        .message(10, &reference(40))
        .message(17, &reference(31))
        .message(17, &reference(32))
        .message(18, &private);
    add(
        20,
        5021,
        ProtoWriter::new()
            .message(1, &drawable(100.0, 200.0, 300.0, 150.0))
            .message(10000, &chart),
    );
    let mut parent = ProtoWriter::new();
    parent.message(3, &reference(31));
    add(
        30,
        5028,
        ProtoWriter::new()
            .message(1, &parent)
            .message(10000, ProtoWriter::new().message(17, &fill(1.0, 0.0, 0.0))),
    );
    add(
        31,
        5028,
        ProtoWriter::new().message(10000, ProtoWriter::new().message(13, &fill(0.0, 0.0, 1.0))),
    );
    add(
        32,
        5028,
        ProtoWriter::new().message(
            10000,
            ProtoWriter::new()
                .message(13, &fill(0.0, 1.0, 0.0))
                .message(17, &fill(0.0, 1.0, 0.0)),
        ),
    );
    add(
        40,
        5023,
        ProtoWriter::new().message(
            10000,
            ProtoWriter::new().varint(20, 1).varint(21, 1).string(23, "Sales"),
        ),
    );
    zip_package(&[("Index/Document.iwa", &w.finish())], false)
}

#[allow(clippy::unnecessary_wraps)] // compared with `Option<Fill>` fields
fn rgb(red: f64, green: f64, blue: f64) -> Option<Fill> {
    Some(Fill::Color(Color {
        red,
        green,
        blue,
        alpha: 1.0,
        ..Color::default()
    }))
}

#[test]
fn keynote_6_charts_read_the_grid_by_row_with_frame_legend_and_title() {
    let deck = open_bytes(deck(1)).unwrap();
    let slide = &deck.slides()[0];
    assert_eq!(slide.charts.len(), 1);
    assert_eq!(slide.order, [Layer::Chart(0)]);
    let chart = &slide.charts[0];
    assert_eq!(chart.kind, ChartKind::Column);
    assert_eq!(
        chart.frame,
        Some(Frame {
            x: 100.0,
            y: 200.0,
            width: 300.0,
            height: 150.0
        })
    );
    assert_eq!(
        chart.legend,
        Some(Frame {
            x: 160.0,
            y: 195.0,
            width: 150.0,
            height: 12.0
        })
    );
    assert_eq!(chart.title.as_deref(), Some("Sales"));
    assert_eq!(chart.categories, ["April", "May"]);
    assert_eq!(chart.series[0].name, "Region 1");
    assert_eq!(chart.series[1].values, [Some(55.0), None]);
    // Column fill (field 13): series 0's private style has none, its parent (theme) has blue.
    assert_eq!(chart.series[0].fill, rgb(0.0, 0.0, 1.0));
    assert_eq!(chart.series[1].fill, rgb(0.0, 1.0, 0.0));
}

#[test]
fn keynote_6_pie_charts_use_the_pie_fill() {
    let pie = open_bytes(deck(5)).unwrap();
    let chart = &pie.slides()[0].charts[0];
    assert_eq!(chart.kind, ChartKind::Pie);
    assert_eq!(chart.series[0].fill, rgb(1.0, 0.0, 0.0));
    let other = open_bytes(deck(11)).unwrap();
    assert_eq!(other.slides()[0].charts[0].kind, ChartKind::Other(11));
}
