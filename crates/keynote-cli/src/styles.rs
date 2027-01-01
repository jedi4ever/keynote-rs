use std::fmt::Write;

use keynote::{Alignment, CharStyle, ListLabel, Paragraph};

/// One paragraph as `[align center] {Helvetica 20pt bold #ff0000}text{...}more`.
pub(crate) fn describe(paragraph: &Paragraph) -> String {
    let mut out = String::new();
    if let Some(alignment) = paragraph.alignment {
        let name = match alignment {
            Alignment::Left => "left",
            Alignment::Right => "right",
            Alignment::Center => "center",
            Alignment::Justified => "justified",
            Alignment::Natural => "natural",
        };
        let _ = write!(out, "[align {name}] ");
    }
    let label = match &paragraph.label {
        Some(ListLabel::Bullet(text) | ListLabel::Number(text)) => format!(" {text}"),
        Some(ListLabel::Image(_)) => " picture".to_owned(),
        None => String::new(),
    };
    if paragraph.level > 0 || !label.is_empty() {
        let _ = write!(out, "[level {}{label}] ", paragraph.level + 1);
    }
    for run in &paragraph.runs {
        let mut style = style(&run.style);
        if let Some(link) = &run.link {
            style.push(format!("link {link}"));
        }
        if let Some(picture) = &run.picture {
            style.push(format!("picture {}", picture.file_name().unwrap_or("not stored")));
        }
        let _ = write!(
            out,
            "{{{}}}{}",
            style.join(" "),
            run.text.replace('\u{2028}', "\n")
        );
    }
    out
}

fn style(style: &CharStyle) -> Vec<String> {
    let mut parts = Vec::new();
    parts.extend(style.font.clone());
    parts.extend(style.size.map(|s| format!("{s}pt")));
    if style.bold == Some(true) {
        parts.push("bold".into());
    }
    if style.italic == Some(true) {
        parts.push("italic".into());
    }
    // Text outputs only know sRGB: a Display P3 colour is shown converted (ADR 0035).
    if let Some(c) = style.color.map(|c| c.to_srgb()) {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        parts.push(format!(
            "#{:02x}{:02x}{:02x}",
            byte(c.red),
            byte(c.green),
            byte(c.blue)
        ));
    }
    parts
}
