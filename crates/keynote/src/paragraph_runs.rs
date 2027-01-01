//! Building and reading the runs of a [`Paragraph`]: text runs and pictures in the line.

use crate::{CharStyle, Paragraph, Run};

impl Paragraph {
    /// The paragraph's plain text.
    #[must_use]
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// Appends text, merging with the last run when style and link are the same.
    pub(crate) fn push(&mut self, text: &str, style: CharStyle, link: Option<&str>) {
        match self.runs.last_mut() {
            Some(last) if last.picture.is_none() && last.style == style && last.link.as_deref() == link => {
                last.text.push_str(text);
            }
            _ if text.is_empty() => {}
            _ => self.runs.push(Run {
                text: text.to_owned(),
                style,
                link: link.map(str::to_owned),
                picture: None,
            }),
        }
    }

    /// Appends a picture that sits in the line, as a run of its own.
    pub(crate) fn push_picture(
        &mut self,
        picture: Box<crate::Media>,
        style: CharStyle,
        link: Option<String>,
    ) {
        let picture = Some(picture);
        let text = String::new();
        self.runs.push(Run {
            text,
            style,
            link,
            picture,
        });
    }

    /// Whether the paragraph shows anything: text other than white space, or a picture.
    #[must_use]
    pub fn has_content(&self) -> bool {
        self.runs.iter().any(|r| r.picture.is_some()) || !self.text().trim().is_empty()
    }
}
