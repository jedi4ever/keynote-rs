//! What a deck holds that the pptx does not show, counted for the one summary line.

use std::collections::BTreeMap;

/// One kind of thing not carried over (or carried over only approximately, which the
/// name says).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Loss {
    /// A build (animation of objects on a slide).
    Build,
    /// A slide transition.
    Transition,
    /// A chart (level 1 draws no charts).
    Chart,
    /// A comment (sticky note).
    Comment,
    /// A picture whose data is not in the file.
    MissingPicture,
    /// A picture in a format PowerPoint does not show (e.g. HEIC).
    UnreadablePicture,
    /// A movie or sound whose data is not in the file, or in a format PowerPoint does not
    /// embed (its poster is shown as a picture when there is one).
    Movie,
    /// A picture of Keynote's own theme, not in the file, painted grey.
    ThemePicture,
    /// A contact or curved shadow, written as a drop shadow.
    ShadowKind,
    /// Text drawn as an outline only (hollow letters), written filled.
    OutlinedText,
    /// A text shadow.
    TextShadow,
    /// A picture bullet, written as a `•`.
    PictureBullet,
    /// A paragraph's right indent.
    RightIndent,
    /// A picture inside a line of text.
    InlinePicture,
    /// A picture turned inside its mask: written unturned in the mask.
    MaskTurn,
}

impl Loss {
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Loss::Build => ("build", "builds"),
            Loss::Transition => ("transition", "transitions"),
            Loss::Chart => ("chart", "charts"),
            Loss::Comment => ("comment", "comments"),
            Loss::MissingPicture => ("picture not in the file", "pictures not in the file"),
            Loss::UnreadablePicture => (
                "picture in a format PowerPoint cannot show",
                "pictures in formats PowerPoint cannot show",
            ),
            Loss::Movie => ("movie or sound not embedded", "movies or sounds not embedded"),
            Loss::ThemePicture => ("theme picture (grey)", "theme pictures (grey)"),
            Loss::ShadowKind => (
                "contact or curved shadow (as a drop shadow)",
                "contact or curved shadows (as drop shadows)",
            ),
            Loss::OutlinedText => ("run of outlined text (filled)", "runs of outlined text (filled)"),
            Loss::TextShadow => ("text shadow", "text shadows"),
            Loss::PictureBullet => ("picture bullet (as a dot)", "picture bullets (as dots)"),
            Loss::RightIndent => ("right indent", "right indents"),
            Loss::InlinePicture => ("picture inside a line of text", "pictures inside lines of text"),
            Loss::MaskTurn => (
                "picture turned inside its mask (unturned)",
                "pictures turned inside their masks (unturned)",
            ),
        }
    }
}

/// Counts of what was not carried over.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LeftOut {
    counts: BTreeMap<Loss, usize>,
}

impl LeftOut {
    /// Counts `n` more of `what`.
    pub fn add(&mut self, what: Loss, n: usize) {
        if n > 0 {
            *self.counts.entry(what).or_default() += n;
        }
    }

    /// How many of `what` were counted.
    #[must_use]
    pub fn count(&self, what: Loss) -> usize {
        self.counts.get(&what).copied().unwrap_or(0)
    }

    /// `3 builds, 1 chart, ...` in a fixed order; `None` when nothing was left out.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let parts: Vec<String> = self
            .counts
            .iter()
            .map(|(what, n)| {
                let (one, many) = what.names();
                format!("{n} {}", if *n == 1 { one } else { many })
            })
            .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_summary_names_each_kind_once_with_its_count() {
        let mut left = LeftOut::default();
        assert_eq!(left.summary(), None);
        left.add(Loss::Chart, 1);
        left.add(Loss::Build, 2);
        left.add(Loss::Build, 1);
        left.add(Loss::Comment, 0);
        assert_eq!(left.summary().unwrap(), "3 builds, 1 chart");
        assert_eq!(left.count(Loss::Build), 3);
    }
}
