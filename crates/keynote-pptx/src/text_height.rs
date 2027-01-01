//! How tall a text sets, estimated without font metrics: for boxes Keynote grows with
//! their text (stored with height 0, or Keynote 1-5 boxes whose frame is a minimum), the
//! pptx needs a height. PowerPoint recomputes it when the text is edited
//! (`spAutoFit`); until then it, and ONLYOFFICE, show the estimate.
//!
//! The estimate: an average character is half an em wide (about right for the sans-serif
//! faces of most decks, narrow for capitals and wide for condensed faces); a line is
//! 1.2 em tall times the paragraph's line spacing (or its fixed spacing); lines wrap at the
//! box's inner width less the paragraph's left margin; spaces before and after add.

use pptx_writer::{Paragraph, Spacing};

use crate::paragraph::NORMAL;

/// Average character width in ems.
const AVERAGE_CHARACTER: f64 = 0.5;

/// The height in points of `paragraphs` set `width` points wide (`None`: no wrapping).
pub(crate) fn estimate(paragraphs: &[Paragraph], width: Option<f64>) -> f64 {
    paragraphs.iter().map(|p| paragraph_height(p, width)).sum()
}

fn paragraph_height(p: &Paragraph, width: Option<f64>) -> f64 {
    let size = p
        .runs
        .iter()
        .filter_map(|r| r.size)
        .fold(p.end_size.unwrap_or(0.0), f64::max);
    let size = if size > 0.0 { size } else { 24.0 };
    let line = match p.line_spacing {
        Some(Spacing::Percent(f)) => f * NORMAL * size,
        Some(Spacing::Points(pt)) => pt,
        None => NORMAL * size,
    };
    let available = width.map(|w| (w - p.margin_left.to_points()).max(size));
    // Each piece between forced line breaks wraps on its own.
    let mut pieces = vec![0.0_f64];
    for r in &p.runs {
        let em = r.size.unwrap_or(size) * AVERAGE_CHARACTER;
        for (k, piece) in r.text.split(['\n', '\u{2028}']).enumerate() {
            if k > 0 {
                pieces.push(0.0);
            }
            if let Some(last) = pieces.last_mut() {
                #[allow(clippy::cast_precision_loss)] // character counts are small
                let count = piece.chars().count() as f64;
                *last += count * em;
            }
        }
    }
    let lines: f64 = pieces
        .iter()
        .map(|w| match available {
            Some(a) if *w > a => (w / a).ceil(),
            _ => 1.0,
        })
        .sum();
    let space = |s: Option<Spacing>| match s {
        Some(Spacing::Points(pt)) => pt,
        Some(Spacing::Percent(f)) => f * NORMAL * size,
        None => 0.0,
    };
    lines * line + space(p.space_before) + space(p.space_after)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pptx_writer::Run;

    fn para(text: &str, size: f64) -> Paragraph {
        Paragraph::new().run(Run::new(text).size(size))
    }

    #[test]
    fn one_short_line_is_one_line_tall() {
        assert_eq!(
            format!("{:.1}", estimate(&[para("Hello", 20.0)], Some(500.0))),
            "24.0"
        );
        assert_eq!(format!("{:.1}", estimate(&[para("Hello", 20.0)], None)), "24.0");
    }

    #[test]
    fn long_text_wraps_at_the_width_and_breaks_add_lines() {
        // 40 characters of 10 points: 200 points of text in a 100-point box: two lines.
        let long = "a".repeat(40);
        assert_eq!(
            format!("{:.1}", estimate(&[para(&long, 10.0)], Some(100.0))),
            "24.0"
        );
        assert_eq!(
            format!(
                "{:.1}",
                estimate(&[para("one\ntwo\u{2028}three", 10.0)], Some(100.0))
            ),
            "36.0"
        );
    }

    #[test]
    fn spacing_counts() {
        let spaced = para("x", 10.0)
            .line_spacing(Spacing::Percent(2.0))
            .space_before(Spacing::Points(5.0));
        assert_eq!(
            format!("{:.1}", estimate(&[spaced, para("y", 10.0)], Some(100.0))),
            "41.0"
        );
        let empty = Paragraph::new().end_size(30.0);
        assert_eq!(format!("{:.1}", estimate(&[empty], Some(100.0))), "36.0");
    }
}
