//! Shapes: a heart from bezier curves with a gradient, a dashed line and a shadow; a square
//! with a hole (the inner square runs the other way round); an open path with arrow heads;
//! a reflected, see-through ellipse.
//!
//! `cargo run -p pptx-writer --example shapes [OUT.pptx]`

use pptx_writer::{
    Color, Dash, Emu, Error, Fill, Geometry, GradientStop, Line, LineCap, LineEnd, LineEndKind, Path,
    Presentation, Reflection, Shadow, Shape, Slide, Transform,
};

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let out = std::env::args().nth(1).unwrap_or_else(|| "shapes.pptx".into());
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut slide = Slide::new();

    let heart = Path::new(600.0, 600.0)
        .move_to(300.0, 150.0)
        .cubic_to(300.0, 0.0, 0.0, 0.0, 0.0, 225.0)
        .cubic_to(0.0, 400.0, 300.0, 500.0, 300.0, 600.0)
        .cubic_to(300.0, 500.0, 600.0, 400.0, 600.0, 225.0)
        .cubic_to(600.0, 0.0, 300.0, 0.0, 300.0, 150.0)
        .close();
    let stops = vec![
        GradientStop::new(0.0, Color::rgb(255, 0, 0)),
        GradientStop::new(1.0, Color::rgb(0, 0, 255)),
    ];
    let shadow = Shadow::new(Color::rgb(0, 0, 0).with_alpha(0.5), pt(20.0), pt(20.0), 45.0);
    let heart = Shape::new(
        Transform::new(pt(200.0), pt(200.0), pt(600.0), pt(600.0)),
        Geometry::Path(heart),
    )
    .fill(Fill::linear(stops, 45.0))
    .line(Line::new(pt(6.0), Color::rgb(0, 0, 0)).dash(Dash::Dash))
    .shadow(shadow);
    slide.push(heart);

    let hole = Path::new(6.0, 6.0)
        .move_to(0.0, 0.0)
        .line_to(6.0, 0.0)
        .line_to(6.0, 6.0)
        .line_to(0.0, 6.0)
        .close()
        .move_to(2.0, 2.0)
        .line_to(2.0, 4.0)
        .line_to(4.0, 4.0)
        .line_to(4.0, 2.0)
        .close();
    let frame = Transform::new(pt(1000.0), pt(200.0), pt(600.0), pt(600.0));
    slide.push(Shape::new(frame, Geometry::Path(hole)).fill(Fill::solid(Color::rgb(0, 0xA0, 0xA0))));

    let arrow = Path::new(800.0, 100.0)
        .move_to(0.0, 100.0)
        .quad_to(400.0, -100.0, 800.0, 100.0);
    let line = Line::new(pt(8.0), Color::rgb(60, 60, 60))
        .cap(LineCap::Round)
        .head(LineEnd::new(LineEndKind::Oval))
        .tail(LineEnd::new(LineEndKind::Triangle));
    slide.push(
        Shape::new(
            Transform::new(pt(200.0), pt(880.0), pt(800.0), pt(100.0)),
            Geometry::Path(arrow),
        )
        .line(line),
    );

    let ellipse = Shape::new(
        Transform::new(pt(1250.0), pt(820.0), pt(300.0), pt(150.0)),
        Geometry::Ellipse,
    )
    .fill(Fill::solid(Color::rgb(255, 140, 0)))
    .opacity(0.6)
    .reflection(Reflection::new(0.5, 0.4));
    slide.push(ellipse);
    deck.push(slide);

    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
