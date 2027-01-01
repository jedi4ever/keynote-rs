//! Tables: a 3 x 3 grid with a merged range, a filled cell and one cell with its own
//! bottom and left borders.
//!
//! `cargo run -p pptx-writer --example tables [OUT.pptx]`

use pptx_writer::{Color, Emu, Error, Fill, Line, Paragraph, Presentation, Run, Slide, Table, TextBody};

fn main() -> Result<(), Error> {
    let pt = Emu::from_points;
    let out = std::env::args().nth(1).unwrap_or_else(|| "tables.pptx".into());
    let mut deck = Presentation::new(pt(1920.0), pt(1080.0));
    let mut table = Table::new(pt(200.0), pt(200.0), vec![pt(400.0); 3], vec![pt(150.0); 3]);
    let grey = Line::new(pt(1.0), Color::rgb(150, 150, 150));
    for r in 0..3 {
        for c in 0..3 {
            let Some(cell) = table.cell_mut(r, c) else {
                continue;
            };
            let text = if (r, c) == (0, 0) {
                "merged 0,0-0,1".to_owned()
            } else {
                format!("{r},{c}")
            };
            cell.text = TextBody::new().paragraph(Paragraph::new().run(Run::new(text).size(24.0)));
            cell.borders.left = Some(grey.clone());
            cell.borders.right = Some(grey.clone());
            cell.borders.top = Some(grey.clone());
            cell.borders.bottom = Some(grey.clone());
        }
    }
    table.merge(0, 0, 1, 2)?;
    if let Some(cell) = table.cell_mut(1, 1) {
        cell.fill = Fill::solid(Color::rgb(255, 255, 0));
    }
    if let Some(cell) = table.cell_mut(2, 2) {
        cell.borders.bottom = Some(Line::new(pt(8.0), Color::rgb(255, 0, 0)));
        cell.borders.left = Some(Line::new(pt(8.0), Color::rgb(0, 0, 255)));
    }
    // A shared edge is written on both cells, so every program draws the same line.
    if let Some(cell) = table.cell_mut(2, 1) {
        cell.borders.right = Some(Line::new(pt(8.0), Color::rgb(0, 0, 255)));
    }
    let mut slide = Slide::new();
    slide.push(table);
    deck.push(slide);
    deck.write(std::fs::File::create(&out)?)?;
    println!("{out}: {} slides", deck.slides.len());
    Ok(())
}
