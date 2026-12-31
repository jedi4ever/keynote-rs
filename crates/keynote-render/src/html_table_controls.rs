//! Cell controls as Keynote draws them (seen in Apple's own previews of public files:
//! libetonyek corpus `Numbers/6/cell-formats.numbers`, cupertino-files fixture
//! `demo07-rules-round3.numbers`): a checkbox is a small grey rounded box, ticked when the
//! value is true, centred in the cell; a star rating is one star per point and a dot for
//! each of the five not reached; sliders, steppers and pop-up menus show their value only.

use keynote::{Cell, CellControl, CellValue, FormatKind};

const STARS: usize = 5;

/// The cell's content: a control's drawing, else its shown text (rich text kept).
pub(crate) fn content(cell: &Cell) -> String {
    let checkbox = cell.control == Some(CellControl::Checkbox)
        || (cell.control.is_none()
            && cell
                .format
                .as_ref()
                .is_some_and(|f| f.kind == FormatKind::Checkbox));
    match (&cell.value, checkbox, cell.control) {
        (CellValue::Bool(ticked), true, _) => checkbox_svg(*ticked),
        (CellValue::Number(n), true, _) => checkbox_svg(*n != 0.0),
        (CellValue::Number(n), _, Some(CellControl::StarRating)) => stars(*n),
        (CellValue::Unread, ..) => String::new(),
        _ => crate::html_table_text::content_html(cell, &cell.shown_text()),
    }
}

fn checkbox_svg(ticked: bool) -> String {
    let tick = if ticked {
        "<path d=\"M4.5 8.5l2.5 3 4.5-7\" fill=\"none\" stroke=\"#222\" stroke-width=\"1.8\"/>"
    } else {
        ""
    };
    format!(
        "<div style=\"text-align:center\"><svg class=\"kn-checkbox\" width=\"0.9em\" height=\"0.9em\" \
         viewBox=\"0 0 16 16\"><rect x=\"1\" y=\"1\" width=\"14\" height=\"14\" rx=\"3\" fill=\"#e6e6e6\" \
         stroke=\"#9a9a9a\"/>{tick}</svg></div>"
    )
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // clamped to 0..=5
fn stars(value: f64) -> String {
    let filled = value.round().clamp(0.0, 5.0) as usize;
    let mut out = "★".repeat(filled);
    out.push_str(&"•".repeat(STARS - filled));
    format!("<span class=\"kn-stars\" style=\"letter-spacing:0.25em\">{out}</span>")
}

#[cfg(test)]
mod tests {
    use keynote::{Cell, CellControl, CellFormat, CellValue, FormatKind};

    use super::content;

    #[test]
    fn checkboxes_and_stars_are_drawn_other_controls_show_their_value() {
        let mut tick = Cell::new(CellValue::Bool(true));
        tick.control = Some(CellControl::Checkbox);
        let html = content(&tick);
        assert!(html.contains("kn-checkbox") && html.contains("<path"), "{html}");
        let mut empty = Cell::new(CellValue::Bool(false));
        empty.format = Some(CellFormat::new(FormatKind::Checkbox));
        assert!(!content(&empty).contains("<path"), "an unticked box");
        let mut rating = Cell::new(CellValue::Number(4.0));
        rating.control = Some(CellControl::StarRating);
        assert!(content(&rating).contains(">★★★★•<"), "{}", content(&rating));
        let mut slider = Cell::new(CellValue::Number(60.0));
        slider.control = Some(CellControl::Slider {
            min: 0.0,
            max: 100.0,
            step: 5.0,
        });
        assert_eq!(content(&slider), "60");
        assert_eq!(content(&Cell::new(CellValue::Unread)), "");
    }
}
