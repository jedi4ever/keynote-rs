//! Pictures: placed, cropped, turned and faded; a picture masked by a path; a picture as
//! the paint of a shape, stretched and tiled.
//!
//! `cargo run -p pptx-writer --example pictures [OUT.pptx]`

#[path = "support/tiny_png.rs"]
mod tiny_png;

use pptx_writer::{
    Color, Emu, Error, Fill, Geometry, Image, Path, Picture, PictureFill, Presentation, Shape, Slide,
    Transform,
};

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let out = std::env::args().nth(1).unwrap_or_else(|| "pictures.pptx".into());
    let colours = [[255, 0, 0], [0, 160, 0], [0, 0, 255], [255, 220, 0]];
    let quarters = Image::new(tiny_png::quadrants(60, 40, colours))?;
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));

    let mut slide = Slide::new();
    slide.push(Picture::new(
        Transform::new(pt(100.0), pt(100.0), pt(600.0), pt(400.0)),
        quarters.clone(),
    ));
    // Only the top right quarter and a bit of the top left: cut 25 % left, 50 % bottom.
    let cropped = Picture::new(
        Transform::new(pt(800.0), pt(100.0), pt(450.0), pt(200.0)),
        quarters.clone(),
    );
    slide.push(cropped.crop(0.25, 0.0, 0.0, 0.5));
    slide.push(
        Shape::rect(Transform::new(pt(700.0), pt(550.0), pt(1100.0), pt(150.0)))
            .fill(Fill::solid(Color::rgb(0, 0, 0))),
    );
    let turned = Transform::new(pt(900.0), pt(500.0), pt(600.0), pt(400.0)).rotated(30.0);
    slide.push(
        Picture::new(turned, quarters.clone())
            .opacity(0.5)
            .description("four coloured quarters"),
    );
    deck.push(slide);

    let mut masks = Slide::new();
    let triangle = Path::new(2.0, 2.0)
        .move_to(1.0, 0.0)
        .line_to(2.0, 2.0)
        .line_to(0.0, 2.0)
        .close();
    let masked = Picture::new(
        Transform::new(pt(100.0), pt(100.0), pt(600.0), pt(600.0)),
        quarters.clone(),
    );
    masks.push(masked.geometry(Geometry::Path(triangle)));
    let stretched = Shape::new(
        Transform::new(pt(800.0), pt(100.0), pt(400.0), pt(400.0)),
        Geometry::Ellipse,
    );
    masks.push(stretched.fill(Fill::picture(quarters.clone())));
    let tiles = Fill::Picture(PictureFill::new(quarters).tiled(0.5));
    masks.push(Shape::rect(Transform::new(pt(1300.0), pt(100.0), pt(500.0), pt(800.0))).fill(tiles));
    deck.push(masks);

    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
