//! Plain text of slides and text blocks, for callers that want words, not layout.

use crate::{Slide, TextBlock};

/// Line breaks inside a paragraph (U+2028) as `\n`.
fn lines(paragraph: &str) -> String {
    paragraph.replace('\u{2028}', "\n")
}

impl TextBlock {
    /// The paragraphs as plain text, one per line; line breaks inside a paragraph become
    /// line breaks too.
    #[must_use]
    pub fn plain_text(&self) -> String {
        self.paragraphs
            .iter()
            .map(|p| lines(p))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

impl Slide {
    /// The slide's title on one line, when the slide has a title block (see
    /// [`TextBlock::title`]): its paragraphs and line breaks joined by spaces.
    #[must_use]
    pub fn title(&self) -> Option<String> {
        let block = self.text.iter().find(|b| b.title)?;
        let words: Vec<&str> = block
            .paragraphs
            .iter()
            .flat_map(|p| p.split('\u{2028}'))
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        Some(words.join(" ")).filter(|t| !t.is_empty())
    }

    /// The text of every text block in stored order, as `kn text` prints it: one paragraph
    /// per line, a blank line between blocks (a block holding only pictures has no text and is
    /// left out). Tables, notes and comments are not included.
    #[must_use]
    pub fn plain_text(&self) -> String {
        self.text
            .iter()
            .filter(|b| !b.paragraphs.is_empty() || b.styled.is_empty())
            .map(TextBlock::plain_text)
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// The speaker notes, one paragraph per line; empty when the slide has none.
    #[must_use]
    pub fn notes_text(&self) -> String {
        self.notes.iter().map(|p| lines(p)).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
mod tests {
    use crate::{Slide, SlideRef, TextBlock};

    fn slide(blocks: Vec<TextBlock>, notes: &[&str]) -> Slide {
        Slide {
            reference: SlideRef::XmlElement(0),
            text: blocks,
            notes: notes.iter().map(|n| (*n).to_owned()).collect(),
            tables: Vec::new(),
            media: Vec::new(),
            shapes: Vec::new(),
            background: None,
            comments: Vec::new(),
            master: None,
            skipped: false,
            depth: 0,
            thumbnail: None,
            order: Vec::new(),
            charts: Vec::new(),

            transition: None,
            builds: Vec::new(),
        }
    }

    fn block(paragraphs: &[&str], title: bool) -> TextBlock {
        TextBlock {
            title,
            ..TextBlock::from_paragraphs(paragraphs.iter().map(|p| (*p).to_owned()))
        }
    }

    #[test]
    fn plain_text_turns_line_breaks_into_lines() {
        assert_eq!(block(&["a\u{2028}b", "c"], false).plain_text(), "a\nb\nc");
        let s = slide(
            vec![
                block(&["one"], false),
                // A block holding only a picture: styled paragraphs, no plain text.
                TextBlock {
                    styled: vec![crate::Paragraph::default()],
                    ..TextBlock::default()
                },
                block(&["two"], false),
            ],
            &["x\u{2028}y"],
        );
        assert_eq!(s.plain_text(), "one\n\ntwo");
        assert_eq!(s.notes_text(), "x\ny");
    }

    #[test]
    fn title_is_the_first_title_block_on_one_line() {
        let s = slide(
            vec![
                block(&["body"], false),
                block(&[" Big\u{2028}idea ", "two"], true),
            ],
            &[],
        );
        assert_eq!(s.title().as_deref(), Some("Big idea two"));
        assert_eq!(slide(vec![block(&["body"], false)], &[]).title(), None);
        assert_eq!(slide(Vec::new(), &[]).plain_text(), "");
    }
}
