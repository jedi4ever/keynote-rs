//! Right-to-left paragraphs (ADR 0045): a paragraph runs right to left when it stores that
//! direction or, with none stored ('natural'), when its first strong letter is of a
//! right-to-left script. Such a paragraph is written with `dir="rtl"`, its indents and list
//! label sit on the right, 'natural' alignment is right-aligned and its tab stops are
//! measured from the right (`tabs.js`).

use keynote::{Alignment, Paragraph, WritingDirection};

/// The paragraph runs right to left.
pub(crate) fn right_to_left(paragraph: &Paragraph) -> bool {
    paragraph.writing_direction() == WritingDirection::RightToLeft
}

/// Where the text lines up on the page: 'natural' (or nothing stored) is the side the
/// paragraph starts on; `None` = left.
pub(crate) fn physical_alignment(paragraph: &Paragraph) -> Option<Alignment> {
    match paragraph.alignment {
        None | Some(Alignment::Natural) if right_to_left(paragraph) => Some(Alignment::Right),
        None | Some(Alignment::Natural | Alignment::Left) => None,
        other => other,
    }
}

/// `css` (or a label's HTML) with left and right padding and margins swapped.
pub(crate) fn mirrored(css: &str) -> String {
    const SIDES: [(&str, &str); 2] = [
        ("padding-left:", "padding-right:"),
        ("margin-left:", "margin-right:"),
    ];
    let mut out = css.to_owned();
    for (left, right) in SIDES {
        out = out
            .replace(left, "\u{1}")
            .replace(right, left)
            .replace('\u{1}', right);
    }
    out
}

#[cfg(test)]
mod tests {
    use keynote::{Alignment, Paragraph, Run, WritingDirection};

    use super::{mirrored, physical_alignment, right_to_left};

    fn paragraph(text: &str, alignment: Option<Alignment>) -> Paragraph {
        Paragraph {
            runs: vec![Run {
                text: text.to_owned(),
                style: keynote::CharStyle::default(),
                link: None,
                picture: None,
            }],
            alignment,
            ..Paragraph::default()
        }
    }

    #[test]
    fn natural_alignment_follows_the_direction() {
        let hebrew = paragraph("שלום", Some(Alignment::Natural));
        assert!(right_to_left(&hebrew));
        assert_eq!(physical_alignment(&hebrew), Some(Alignment::Right));
        assert_eq!(
            physical_alignment(&paragraph("שלום", None)),
            Some(Alignment::Right)
        );
        assert_eq!(
            physical_alignment(&paragraph("שלום", Some(Alignment::Left))),
            None
        );
        assert_eq!(
            physical_alignment(&paragraph("Hello", Some(Alignment::Natural))),
            None
        );
        let stored = Paragraph {
            direction: Some(WritingDirection::RightToLeft),
            ..paragraph("Hello", None)
        };
        assert!(right_to_left(&stored));
    }

    #[test]
    fn mirroring_swaps_both_sides() {
        assert_eq!(
            mirrored("padding-left:36.0px;padding-right:8.0px;margin-left:-20.0px"),
            "padding-right:36.0px;padding-left:8.0px;margin-right:-20.0px"
        );
    }

    #[test]
    fn a_right_to_left_list_paragraph_puts_its_label_and_indents_on_the_right() {
        let mut list = paragraph("مرحبا\tعالم", Some(Alignment::Natural));
        list.label = Some(keynote::ListLabel::Bullet("•".to_owned()));
        list.label_indent = Some(10.0);
        list.text_indent = Some(30.0);
        list.right_indent = Some(5.0);
        list.tab_interval = Some(36.0);
        let mut out = String::new();
        crate::html_paragraph::paragraph_html(&list, &mut out);
        assert!(out.starts_with("<p dir=\"rtl\" "), "{out}");
        assert!(out.contains("padding-right:40.0px;"), "{out}");
        assert!(out.contains("padding-left:5.0px;"), "{out}");
        assert!(out.contains("margin-right:-30.0px"), "{out}");
        assert!(!out.contains("text-align"), "{out}");
        let mut left = String::new();
        crate::html_paragraph::paragraph_html(&paragraph("שלום", Some(Alignment::Left)), &mut left);
        assert!(left.contains("text-align:left;"), "{left}");
        let mut latin = String::new();
        crate::html_paragraph::paragraph_html(&paragraph("Hello", None), &mut latin);
        assert!(!latin.contains("dir="), "{latin}");
    }
}
