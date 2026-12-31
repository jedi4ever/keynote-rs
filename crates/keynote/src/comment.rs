//! Comments on slides (facts: `docs/format/apxl.md` and `docs/format/keynote-iwa.md`,
//! "Comments"; ADR 0043).

use crate::{Color, Frame, Layer};

/// A comment on a slide: a free note (sticky note), or one attached to an object or to a
/// range of its text.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Comment {
    /// Who wrote it, when stored (Keynote 6+; Keynote 4-5 type the author's name and the
    /// time into the first paragraph instead, which stays text).
    pub author: Option<String>,
    /// Its paragraphs; empty for an empty comment.
    pub paragraphs: Vec<String>,
    /// When it was written or last changed: seconds since 2001-01-01 00:00 UTC (Keynote
    /// 6+, one time per comment; see [`Comment::date_text`]).
    pub date: Option<f64>,
    /// Its colour: the note's fill (Keynote 3-5), its author's colour (Keynote 6+).
    pub color: Option<Color>,
    /// Where it sits on the slide: the note's own frame, or the frame of the object it is
    /// attached to.
    pub frame: Option<Frame>,
    /// What it is attached to.
    pub anchor: CommentAnchor,
}

/// What a comment is attached to.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum CommentAnchor {
    /// Nothing: a free note on the slide, at its own frame (every comment Keynote 3-5
    /// store, and Keynote 6+ comment drawables).
    #[default]
    Note,
    /// A slide object (Keynote 6+): the layer it was drawn as, when it drew anything.
    Object(Option<Layer>),
    /// A range of an object's text (a highlight, Keynote 6+): the layer the text was drawn
    /// as and the highlighted text.
    Text {
        /// The text object's layer, when it drew.
        layer: Option<Layer>,
        /// The highlighted text.
        quote: String,
    },
}

impl Comment {
    /// The date as `YYYY-MM-DD HH:MM UTC`, when stored.
    #[must_use]
    pub fn date_text(&self) -> Option<String> {
        let (year, month, day, hour, minute, _) = crate::calendar(self.date?);
        Some(format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC"))
    }

    /// True for a free note, which libetonyek prints; it skips attached comments.
    #[must_use]
    pub fn is_note(&self) -> bool {
        self.anchor == CommentAnchor::Note
    }

    /// Who, when and on what, for headings: `Ada, 2013-10-31 13:31 UTC, on "Title"`;
    /// empty when nothing of it is stored.
    #[must_use]
    pub fn heading(&self) -> String {
        let place = match &self.anchor {
            CommentAnchor::Note => None,
            CommentAnchor::Object(_) => Some("on an object".to_owned()),
            CommentAnchor::Text { quote, .. } => Some(format!("on \u{201c}{quote}\u{201d}")),
        };
        let parts = [self.author.clone(), self.date_text(), place];
        parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::{Comment, CommentAnchor};

    #[test]
    fn dates_print_in_utc() {
        // Dir 9 `comment2.key`: 404919074.1 s, a comment Keynote 4 timed 14:31 in Prague.
        let comment = Comment {
            date: Some(404_919_074.1),
            ..Comment::default()
        };
        assert_eq!(comment.date_text().as_deref(), Some("2013-10-31 13:31 UTC"));
        assert_eq!(Comment::default().date_text(), None);
    }

    #[test]
    fn headings_name_author_time_and_place() {
        let comment = Comment {
            author: Some("Ada".into()),
            date: Some(404_919_074.1),
            anchor: CommentAnchor::Text {
                layer: None,
                quote: "Title".into(),
            },
            ..Comment::default()
        };
        assert_eq!(
            comment.heading(),
            "Ada, 2013-10-31 13:31 UTC, on \u{201c}Title\u{201d}"
        );
        let object = Comment {
            anchor: CommentAnchor::Object(None),
            ..Comment::default()
        };
        assert_eq!(object.heading(), "on an object");
        assert_eq!(Comment::default().heading(), "");
    }
}
