//! Slides: backgrounds (colour, gradient, picture), speaker notes with characters XML
//! must escape, and a hidden slide; at 1024 x 768 to show another slide size.
//!
//! `cargo run -p pptx-writer --example slides [OUT.pptx]`

#[path = "support/tiny_png.rs"]
mod tiny_png;

use pptx_writer::{
    Color, Emu, Error, Fill, GradientStop, Image, Paragraph, Presentation, Run, Shape, Slide, TextBody,
    Transform,
};

fn caption(text: &str) -> Shape {
    let pt = Emu::from_points;
    let body = TextBody::new()
        .paragraph(Paragraph::new().run(Run::new(text).size(40.0).color(Color::rgb(255, 255, 255))));
    Shape::text_box(Transform::new(pt(60.0), pt(60.0), pt(900.0), pt(80.0)), body)
}

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let out = std::env::args().nth(1).unwrap_or_else(|| "slides.pptx".into());
    let mut deck = Presentation::new(pt(1024.0), pt(768.0));
    deck.title = Some("Backgrounds & notes".into());

    let mut solid = Slide::new().background(Fill::solid(Color::rgb(0x1E, 0x88, 0xE5)));
    solid.push(caption("colour"));
    deck.push(
        solid.notes(
            "Notes for this slide: \u{fc}n\u{ef}c\u{f6}d\u{e9} & <angle> \"quotes\"\nsecond paragraph",
        ),
    );

    let stops = vec![
        GradientStop::new(0.0, Color::rgb(0xFF, 0xEB, 0x3B)),
        GradientStop::new(1.0, Color::rgb(0xE9, 0x1E, 0x63)),
    ];
    let mut gradient = Slide::new().background(Fill::linear(stops, 90.0));
    gradient.push(caption("gradient, top to bottom"));
    deck.push(gradient);

    let picture = Image::new(tiny_png::quadrants(
        32,
        24,
        [[120, 60, 0], [160, 90, 20], [90, 40, 0], [60, 30, 0]],
    ))?;
    let mut pictured = Slide::new().background(Fill::picture(picture));
    pictured.push(caption("picture, stretched"));
    deck.push(pictured);

    let mut hidden = Slide::new().hidden(true);
    hidden.push(caption("hidden in the show"));
    deck.push(hidden);

    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
