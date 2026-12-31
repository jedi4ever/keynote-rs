//! Which way text runs (ADR 0045): a paragraph's writing direction and a text box's
//! columns.

/// The writing direction of a paragraph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritingDirection {
    /// Left to right (Latin, Cyrillic, Greek, CJK, Devanagari...).
    LeftToRight,
    /// Right to left (Arabic, Hebrew...).
    RightToLeft,
}

/// Equal columns of a text box: text fills one column, then the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Columns {
    /// How many columns (2 or more; one column is no columns).
    pub count: u32,
    /// The space between two columns as a fraction of the box's inner width.
    pub gap: f64,
}

impl crate::Paragraph {
    /// The direction the paragraph runs in: the stored one, else ('natural') that of its
    /// first strongly directed letter, else left to right.
    #[must_use]
    pub fn writing_direction(&self) -> WritingDirection {
        self.direction
            .or_else(|| natural_direction(&self.text()))
            .unwrap_or(WritingDirection::LeftToRight)
    }
}

/// The direction of `text` when its paragraph's direction is 'natural' (nothing stored):
/// that of its first strongly directed letter, as the Unicode bidirectional algorithm
/// (rules P2, P3) has it; `None` for text without one (digits, punctuation).
#[must_use]
pub fn natural_direction(text: &str) -> Option<WritingDirection> {
    text.chars().find_map(|c| {
        if right_to_left(c) {
            Some(WritingDirection::RightToLeft)
        } else if c.is_alphabetic() {
            Some(WritingDirection::LeftToRight)
        } else {
            None
        }
    })
}

/// A letter of a right-to-left script: Hebrew, Arabic, Syriac, Thaana, N'Ko, Samaritan,
/// Mandaic and their presentation forms, and the right-to-left blocks beyond the BMP.
fn right_to_left(c: char) -> bool {
    let c = u32::from(c);
    matches!(
        c,
        0x05D0..=0x05EA
            | 0x05EF..=0x05F4
            | 0x0608
            | 0x060B
            | 0x060D
            | 0x061B..=0x064A
            | 0x066D..=0x066F
            | 0x0671..=0x06D5
            | 0x06E5..=0x06E6
            | 0x06EE..=0x06EF
            | 0x06FA..=0x070D
            | 0x0710..=0x07A5
            | 0x07B1
            | 0x07C0..=0x07EA
            | 0x0800..=0x0815
            | 0x0840..=0x0858
            | 0x0860..=0x08C9
            | 0xFB1D
            | 0xFB1F..=0xFB28
            | 0xFB2A..=0xFDFF
            | 0xFE70..=0xFEFC
            | 0x10800..=0x10FFF
            | 0x1E800..=0x1EFFF
    )
}

#[cfg(test)]
mod tests {
    use super::{natural_direction, WritingDirection};

    #[test]
    fn the_first_strong_letter_sets_the_natural_direction() {
        assert_eq!(
            natural_direction("שלום world"),
            Some(WritingDirection::RightToLeft)
        );
        assert_eq!(
            natural_direction("12. مرحبا"),
            Some(WritingDirection::RightToLeft)
        );
        assert_eq!(
            natural_direction("Hello שלום"),
            Some(WritingDirection::LeftToRight)
        );
        assert_eq!(natural_direction("日本語"), Some(WritingDirection::LeftToRight));
        assert_eq!(natural_direction("हिन्दी"), Some(WritingDirection::LeftToRight));
        assert_eq!(natural_direction("1, 2 - 3"), None);
    }
}
