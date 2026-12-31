//! Character properties beyond font, size, weight and colour (ADR 0038): letter spacing,
//! underline and strike-through, outline, shadow, baseline, capitals, highlight and the
//! language. `None` = not stored anywhere in the style chain.

use crate::{Color, Shadow};

/// The extra character properties of a run, after style inheritance.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextEffects {
    /// Letter spacing (Keynote's \"character spacing\") as a fraction of the font size:
    /// `-0.01` = 1 % tighter.
    pub tracking: Option<f64>,
    /// Underline.
    pub underline: Option<TextLine>,
    /// Strike-through.
    pub strikethrough: Option<TextLine>,
    /// Outlined (hollow) letters: `Some(true)` draws only the letters' outline.
    pub outline: Option<bool>,
    /// The text's shadow; `None` also when the stored shadow is switched off.
    pub shadow: Option<Shadow>,
    /// Superscript or subscript.
    pub script: Option<Script>,
    /// Baseline shift in points, upwards.
    pub baseline_shift: Option<f64>,
    /// Capitals.
    pub capitals: Option<Capitals>,
    /// The colour behind the letters (highlight).
    pub highlight: Option<Color>,
    /// The text's language as stored, e.g. `en`, `fr`, `en_US`.
    pub language: Option<String>,
    /// Ligatures (ADR 0045).
    pub ligatures: Option<Ligatures>,
}

/// Which ligatures the font may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ligatures {
    /// None (`fi` stays two letters).
    None,
    /// The font's usual ones (stored, so it overrides an inherited setting).
    Default,
    /// All, the rare ones too.
    All,
}

impl Ligatures {
    /// 0 none, 1 default, 2 all (the corpus stores 0; 1 and 2 inferred); other values are
    /// not read.
    pub(crate) fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Ligatures::None),
            1 => Some(Ligatures::Default),
            2 => Some(Ligatures::All),
            _ => None,
        }
    }
}

/// An underline or strike-through line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextLine {
    /// No line (stored, so it overrides an inherited line).
    None,
    /// One line.
    Single,
    /// Two lines.
    Double,
}

/// Superscript and subscript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    /// On the baseline (stored, so it overrides an inherited setting).
    Normal,
    /// Superscript: smaller and raised.
    Superscript,
    /// Subscript: smaller and lowered.
    Subscript,
}

/// Capitalisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Capitals {
    /// As typed (stored, so it overrides an inherited setting).
    Normal,
    /// All capitals.
    AllCaps,
    /// Small capitals.
    SmallCaps,
    /// The first letter of each word a capital.
    TitleCaps,
}

impl TextEffects {
    /// Each property of `self`, else the one of `fallback`.
    #[must_use]
    pub(crate) fn or(self, fallback: &TextEffects) -> TextEffects {
        TextEffects {
            tracking: self.tracking.or(fallback.tracking),
            underline: self.underline.or(fallback.underline),
            strikethrough: self.strikethrough.or(fallback.strikethrough),
            outline: self.outline.or(fallback.outline),
            shadow: self.shadow.or_else(|| fallback.shadow.clone()),
            script: self.script.or(fallback.script),
            baseline_shift: self.baseline_shift.or(fallback.baseline_shift),
            capitals: self.capitals.or(fallback.capitals),
            highlight: self.highlight.or(fallback.highlight),
            language: self.language.or_else(|| fallback.language.clone()),
            ligatures: self.ligatures.or(fallback.ligatures),
        }
    }
}

impl TextLine {
    /// The line for a stored number: 0 none, 1 single, 2 double; other values are not read.
    pub(crate) fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(TextLine::None),
            1 => Some(TextLine::Single),
            2 => Some(TextLine::Double),
            _ => None,
        }
    }
}

impl Script {
    /// 0 normal, 1 superscript, 2 subscript; other values are not read.
    pub(crate) fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Script::Normal),
            1 => Some(Script::Superscript),
            2 => Some(Script::Subscript),
            _ => None,
        }
    }
}

impl Capitals {
    /// 0 normal, 1 all caps, 2 small caps, 3 title caps; other values are not read.
    pub(crate) fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Capitals::Normal),
            1 => Some(Capitals::AllCaps),
            2 => Some(Capitals::SmallCaps),
            3 => Some(Capitals::TitleCaps),
            _ => None,
        }
    }
}
