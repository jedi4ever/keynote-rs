//! Text: the slide size, runs in several fonts and colours, per-paragraph alignment and
//! line spacing, a two-level list with its own bullets, and a link on one run.
//!
//! `cargo run -p pptx-writer --example text [OUT.pptx]`

use pptx_writer::{
    Align, Bullet, Color, Emu, Error, Line, Paragraph, Presentation, Run, Shape, Slide, Spacing, TextBody,
    Transform,
};

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let out = std::env::args().nth(1).unwrap_or_else(|| "text.pptx".into());
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let frame = Transform::new(pt(200.0), pt(150.0), pt(1500.0), pt(700.0));

    let mut runs = Slide::new();
    runs.push(Shape::rect(frame).line(Line::new(pt(1.0), Color::rgb(160, 160, 160))));
    let first = Paragraph::new()
        .align(Align::Center)
        .run(
            Run::new("Serif bold red ")
                .font("Liberation Serif")
                .size(48.0)
                .bold(true)
                .color(Color::rgb(0xC0, 0, 0)),
        )
        .run(
            Run::new("sans italic green ")
                .font("Liberation Sans")
                .size(32.0)
                .italic(true)
                .color(Color::rgb(0, 0xA0, 0)),
        )
        .run(
            Run::new("mono bold-italic blue")
                .font("Liberation Mono")
                .size(24.0)
                .bold(true)
                .italic(true)
                .color(Color::rgb(0, 0, 0xC0)),
        );
    let right = Paragraph::new()
        .align(Align::Right)
        .run(Run::new("Right aligned paragraph").size(28.0));
    let double = Paragraph::new().line_spacing(Spacing::Percent(2.0)).run(
        Run::new("Double spaced line one, long enough to wrap onto a second line inside the box.").size(28.0),
    );
    let body = TextBody::new()
        .insets(pptx_writer::Insets::ZERO)
        .paragraph(first)
        .paragraph(right)
        .paragraph(double);
    runs.push(Shape::text_box(frame, body));
    deck.push(runs);

    let mut list = Slide::new();
    let level_one = Bullet::char("\u{27a4}").color(Color::rgb(0xC0, 0, 0));
    let level_two = Bullet::char("\u{2013}");
    let item = |text: &str, level: u8| {
        let (bullet, left, hang) = if level == 0 {
            (&level_one, 60.0, 60.0)
        } else {
            (&level_two, 160.0, 50.0)
        };
        Paragraph::new()
            .level(level)
            .indents(pt(left), pt(-hang))
            .bullet(bullet.clone())
            .run(Run::new(text).size(36.0))
    };
    let items = [
        ("First level one", 0),
        ("Second level a", 1),
        ("Second level b", 1),
        ("First level two", 0),
    ];
    let body = items.iter().fold(TextBody::new(), |body, (text, level)| {
        body.paragraph(item(text, *level))
    });
    list.push(Shape::text_box(
        Transform::new(pt(200.0), pt(150.0), pt(1500.0), pt(800.0)),
        body,
    ));
    deck.push(list);

    let mut link = Slide::new();
    let para = Paragraph::new().run(Run::new("Go to ").size(40.0)).run(
        Run::new("example.com")
            .size(40.0)
            .link("https://example.com/?a=1&b=2"),
    );
    link.push(Shape::text_box(
        Transform::new(pt(200.0), pt(400.0), pt(1500.0), pt(120.0)),
        TextBody::new().paragraph(para),
    ));
    deck.push(link);

    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
