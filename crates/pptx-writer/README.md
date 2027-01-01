# pptx-writer

Writes PowerPoint presentations (`.pptx`, ECMA-376 PresentationML) from a small Rust model:
slides with text boxes, shapes drawn from paths, pictures, tables, movies and sounds, with
backgrounds, speaker notes and links. Pure Rust, no `unsafe`, one dependency (the `zip`
crate with `deflate`), builds for `wasm32-unknown-unknown`.

```rust
use pptx_writer::{Color, Emu, Fill, Paragraph, Presentation, Run, Shape, Slide, TextBody, Transform};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pt = Emu::from_points;
    let mut deck = Presentation::new(pt(960.0), pt(540.0));
    let mut slide = Slide::new().background(Fill::solid(Color::rgb(0x1E, 0x88, 0xE5)));
    let title = TextBody::new().paragraph(Paragraph::new().run(Run::new("Hello").size(48.0).bold(true)));
    slide.push(Shape::text_box(Transform::new(pt(60.0), pt(40.0), pt(840.0), pt(100.0)), title));
    deck.push(slide.notes("Say hello."));
    std::fs::write("hello.pptx", deck.to_bytes()?)?;
    Ok(())
}
```

## What it writes

| feature | in the model |
|---|---|
| slide size | `Presentation::new(width, height)`, 1 to 56 inches a side |
| text boxes | `TextBody` (insets, wrap, anchor, grow or shrink, columns), `Paragraph` (alignment, list level, indents, line spacing, space before and after, bullet character with its own font, colour and size, tab stops, right to left), `Run` (font, size, colour, bold, italic, underline, strike-through, highlight, capitals, letter spacing, baseline, language, link) |
| pictures | `Picture`: crop, rotation and mirroring, opacity, a path as mask, line, shadow, reflection, alternative text |
| shapes | `Shape` with `Geometry::Rect`, `Ellipse` or a `Path` (lines, cubic and quadratic curves, several sub-paths); fills: solid, linear and radial gradients, pictures (stretched, inset, cropped, tiled, see-through); lines: width, colour, preset or custom dashes, caps, end marks; shadow; reflection; opacity |
| tables | `Table`: column widths, row heights, merged ranges, per-cell fill, a line per side, margins, vertical alignment, text |
| backgrounds | `Slide::background`: colour, gradient or picture |
| speaker notes | `Slide::notes` |
| links | `Run::link`, an outside address |
| movies and sounds | `Movie`: the file embedded (mp4, mov, m4v, avi, wmv, mpg; wav, mp3, m4a, aiff, wma) with a poster picture |
| hidden slides | `Slide::hidden` |

Each distinct picture or movie is stored once in the package, however often it is used.
Values outside what the format can hold are held at its limits, so no input makes the
writer panic; the only error besides I/O is a slide size PowerPoint cannot open (and
`Table::merge` refuses ranges that leave the table or overlap).

## What it does not do (version 0.1)

Every object is placed directly on its slide: the package has one blank master and layout
and a minimal theme, and no placeholders. Not written: masters, layouts and themes of your
own, charts, SmartArt, groups, animations and transitions, embedded fonts, comments, links
to other slides. It reads no files.

## Examples

One per feature group, each writing a `.pptx` (`cargo run -p pptx-writer --example NAME
[OUT.pptx]`): `text`, `pictures`, `shapes`, `tables`, `slides` (backgrounds, notes,
hidden, another slide size), `media` (a sound made on the spot; give a movie file as a
second argument to add a movie).

## How it is checked

The tests (`cargo test -p pptx-writer`, nothing else needed) unzip each written package
and read it back as a consumer would: every XML part must be well-formed, every part must
have a content type, every relationship must point at a part that exists, and each test
checks what a user would notice (the second run is bold, 32 pt, green; the merged cell
spans two columns; the picture shows its top right quarter).

Outside the tests, files were validated against the ECMA-376 Transitional schemas and
rendered with ONLYOFFICE's converter; neither is needed to build or test. PowerPoint itself
has not been used to check the output yet.

## Licence

MIT.
