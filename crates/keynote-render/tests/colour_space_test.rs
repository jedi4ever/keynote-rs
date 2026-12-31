//! Display P3 colours (Keynote 6+ colour field 12 = 2) stay wide-gamut in the model and reach
//! the page as `color(display-p3 ...)` after an sRGB fallback (ADR 0035).

use iwork_testkit::{zip_package, ArchiveSpec, IwaWriter, ProtoWriter};
use keynote::{open_bytes, Color, ColorSpace, Fill};

const P3_RED: [f32; 3] = [0.858_823_54, 0.231_372_57, 0.149_019_61];

fn reference(id: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, id);
    w
}

/// Colour `{1: 1, 3..6: r g b a, 12: space}` (1 = sRGB, 2 = Display P3).
fn color(rgb: [f32; 3], space: u64) -> ProtoWriter {
    let mut w = ProtoWriter::new();
    w.varint(1, 1)
        .fixed32(3, rgb[0].to_bits())
        .fixed32(4, rgb[1].to_bits())
        .fixed32(5, rgb[2].to_bits())
        .fixed32(6, 1.0_f32.to_bits())
        .varint(12, space);
    w
}

/// A shape of 100 x 100 at (10, 20) whose shape style `style` has the properties `props`.
fn shape(add: &mut dyn FnMut(u64, u32, &ProtoWriter), id: u64, style: u64, props: &ProtoWriter) {
    let mut point = ProtoWriter::new();
    point
        .fixed32(1, 10.0_f32.to_bits())
        .fixed32(2, 20.0_f32.to_bits());
    let mut size = ProtoWriter::new();
    size.fixed32(1, 100.0_f32.to_bits())
        .fixed32(2, 100.0_f32.to_bits());
    let mut geometry = ProtoWriter::new();
    geometry.message(1, &point).message(2, &size);
    let mut inner = ProtoWriter::new();
    inner
        .message(1, ProtoWriter::new().message(1, &geometry))
        .message(2, &reference(style));
    add(id, 2011, ProtoWriter::new().message(1, &inner));
    add(
        style,
        2025,
        ProtoWriter::new().message(1, ProtoWriter::new().message(11, props)),
    );
}

/// One slide: a P3 fill with a P3 drop shadow, a gradient with one P3 stop, P3 text.
fn deck() -> keynote::Presentation {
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
    let mut drawables = ProtoWriter::new();
    for id in [20, 30, 50] {
        drawables.message(7, &reference(id));
    }
    add(10, 5, &drawables);
    let mut shadow = ProtoWriter::new();
    shadow
        .message(1, &color([0.0, 0.8, 0.2], 2))
        .fixed32(2, 90.0_f32.to_bits())
        .fixed32(3, 4.0_f32.to_bits())
        .varint(4, 6)
        .varint(6, 1);
    let mut flat = ProtoWriter::new();
    flat.message(1, ProtoWriter::new().message(1, &color(P3_RED, 2)))
        .message(4, &shadow);
    shape(&mut add, 20, 21, &flat);
    let stop = |rgb: [f32; 3], space: u64, at: f32| {
        let mut s = ProtoWriter::new();
        s.message(1, &color(rgb, space)).fixed32(2, at.to_bits());
        s
    };
    let mut gradient = ProtoWriter::new();
    gradient
        .varint(1, 0)
        .message(2, &stop(P3_RED, 2, 0.0))
        .message(2, &stop([0.0, 0.0, 1.0], 1, 1.0));
    let mut graded = ProtoWriter::new();
    graded.message(1, ProtoWriter::new().message(2, &gradient));
    shape(&mut add, 30, 31, &graded);
    add(50, 2011, ProtoWriter::new().message(2, &reference(51)));
    add(
        60,
        2022,
        ProtoWriter::new().message(11, ProtoWriter::new().message(7, &color(P3_RED, 2))),
    );
    let mut entry = ProtoWriter::new();
    entry.varint(1, 0).message(2, &reference(60));
    let mut storage = ProtoWriter::new();
    storage
        .string(3, "text")
        .message(5, ProtoWriter::new().message(1, &entry));
    add(51, 2001, &storage);
    open_bytes(zip_package(&[("Index/Document.iwa", &w.finish())], false)).unwrap()
}

fn kept(c: &Color, rgb: [f32; 3]) {
    assert_eq!(c.space, ColorSpace::DisplayP3, "{c:?}");
    let stored = [c.red, c.green, c.blue].map(|v| format!("{v:.4}"));
    assert_eq!(stored, rgb.map(|v| format!("{v:.4}")), "{c:?}");
}

#[test]
fn the_model_keeps_display_p3_values_and_converts_on_request() {
    let deck = deck();
    let slide = &deck.slides()[0];
    let Some(Fill::Color(fill)) = &slide.shapes[0].fill else {
        panic!("{:?}", slide.shapes[0])
    };
    kept(fill, P3_RED);
    kept(&slide.shapes[0].shadow.as_ref().unwrap().color, [0.0, 0.8, 0.2]);
    let Some(Fill::Gradient { stops, .. }) = &slide.shapes[1].fill else {
        panic!()
    };
    kept(&stops[0].1, P3_RED);
    assert_eq!(stops[1].1.space, ColorSpace::Srgb);
    let text = slide.text[0].styled[0].runs[0].style.color.unwrap();
    kept(&text, P3_RED);
    // The sRGB view is what the reader returned before: converted and clipped.
    let srgb = fill.to_srgb();
    assert_eq!(srgb.space, ColorSpace::Srgb);
    let bytes = [srgb.red, srgb.green, srgb.blue].map(|v| format!("{:.0}", v * 255.0));
    assert_eq!(bytes, ["238", "34", "13"]);
}

#[test]
fn the_page_gives_the_srgb_fallback_then_the_display_p3_colour() {
    let html = keynote_render::slide_html(&deck(), 0, &|e: &str| e.to_owned());
    let p3 = "color(display-p3 0.8588 0.2314 0.1490 / 1)";
    for wanted in [
        format!("background:rgba(238,34,13,1);background:{p3};"),
        format!("color:rgba(238,34,13,1);color:{p3};"),
        format!(
            "background:linear-gradient(90.0deg,rgba(238,34,13,1) 0.0%,rgba(0,0,255,1) 100.0%);\
background:linear-gradient(90.0deg,{p3} 0.0%,rgba(0,0,255,1) 100.0%);"
        ),
        "filter:drop-shadow(0.0px 4.0px 6.0px rgba(0,208,0,1));\
filter:drop-shadow(0.0px 4.0px 6.0px color(display-p3 0.0000 0.8000 0.2000 / 1))"
            .to_owned(),
    ] {
        assert!(html.contains(&wanted), "missing {wanted}\nin {html}");
    }
}
