//! Styled text: paragraphs of runs with resolved character properties.

/// An RGB colour with alpha, each 0.0 to 1.0, in the colour space `space` (ADR 0035).
/// [`Color::to_srgb`] gives the sRGB view for outputs that only know sRGB.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Color {
    /// Red.
    pub red: f64,
    /// Green.
    pub green: f64,
    /// Blue.
    pub blue: f64,
    /// Opacity.
    pub alpha: f64,
    /// The space `red`, `green` and `blue` are in.
    pub space: ColorSpace,
}

/// The colour space of a [`Color`]'s channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum ColorSpace {
    /// sRGB (every colour of Keynote 1-5 files, Keynote 6+ colour field 12 = 1 or missing).
    #[default]
    Srgb,
    /// Display P3 (Keynote 6+ colour field 12 = 2): wider than sRGB, same white point and
    /// transfer curve.
    DisplayP3,
}

/// Character properties of a run after style inheritance; `None` = not stored anywhere
/// in the chain (the application default applies).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CharStyle {
    /// PostScript font name, e.g. `Helvetica-Light`.
    pub font: Option<String>,
    /// Font size in points.
    pub size: Option<f64>,
    /// Bold.
    pub bold: Option<bool>,
    /// Italic.
    pub italic: Option<bool>,
    /// Text colour.
    pub color: Option<Color>,
    /// Letter spacing, underline, baseline, capitals, language... (ADR 0038).
    pub effects: crate::TextEffects,
}

/// Paragraph alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Centred.
    Center,
    /// Justified.
    Justified,
    /// Follows the writing direction.
    Natural,
}

/// A stretch of text with one character style.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// The text; a line break is U+2028, a tab `\t`.
    pub text: String,
    /// Its character properties.
    pub style: CharStyle,
    /// The hyperlink target, when the run is link text.
    pub link: Option<String>,
}

/// The label in front of a list paragraph.
#[derive(Debug, Clone, PartialEq)]
pub enum ListLabel {
    /// A bullet character, e.g. `•`.
    Bullet(String),
    /// A number already formatted for this paragraph, e.g. `3.`, `(iv)`, `B)`.
    Number(String),
    /// A picture bullet: its package entry, when stored.
    Image(Option<String>),
}

/// A styled paragraph.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Paragraph {
    /// Runs in order; adjacent runs differ in style.
    pub runs: Vec<Run>,
    /// Alignment, when stored.
    pub alignment: Option<Alignment>,
    /// List level, from 0 (also 0 outside lists).
    pub level: u32,
    /// The list label, for list paragraphs.
    pub label: Option<ListLabel>,
    /// Keynote 2-5: the label its list style gives the level above this paragraph's (the
    /// title level for a first-level paragraph); `None` when that level has no label.
    pub parent_label: Option<ListLabel>,
    /// Where the label starts, in points from the text box's inner left edge.
    pub label_indent: Option<f64>,
    /// Keynote 2-5: where the text starts, in points after the label indent, when stored
    /// (ADR 0047).
    pub text_indent: Option<f64>,
    /// Label colour: the list style's own label colour, else the paragraph style's text
    /// colour (not the runs' overrides), when stored (ADR 0047).
    pub label_color: Option<Color>,
    /// Label font (PostScript name), when the list style gives the label its own.
    pub label_font: Option<String>,
    /// A picture label's picture of Keynote's own theme (`theme/name`), named by the deck
    /// but not stored in it (ADR 0047).
    pub label_asset: Option<String>,
    /// Width of the label in ems of the text (Keynote 6+): the text starts this far after
    /// the label indent.
    pub label_width: Option<f64>,
    /// Label size relative to the text (1.0 = same size).
    pub label_scale: Option<f64>,
    /// Space above, in points.
    pub space_before: Option<f64>,
    /// Space below, in points.
    pub space_after: Option<f64>,
    /// Line spacing: a multiple of the normal line height in [`crate::LineSpacingMode::Relative`]
    /// mode, else points (see `line_spacing_mode`).
    pub line_spacing: Option<f64>,
    /// How `line_spacing` is measured.
    pub line_spacing_mode: crate::LineSpacingMode,
    /// Where the first line starts, in points from the text box's inner left edge (not
    /// from `left_indent`), when stored.
    pub first_line_indent: Option<f64>,
    /// Where the other lines start, in points from the inner left edge, when stored.
    pub left_indent: Option<f64>,
    /// Space kept free at the right, in points from the inner right edge, when stored.
    pub right_indent: Option<f64>,
    /// The paragraph's own tab stops, left to right.
    pub tab_stops: Vec<crate::TabStop>,
    /// The distance between default tab stops after the last own stop, in points.
    pub tab_interval: Option<f64>,
    /// How many empty paragraphs sit right before this one in the text (they are not
    /// kept as paragraphs, but Keynote shows their lines).
    pub blank_before: u32,
    /// The character style of each of those empty paragraphs, in order (Keynote 6+: the
    /// style at its line end); a field left `None` is not known.
    pub blank_styles: Vec<CharStyle>,
    /// The writing direction, when stored; `None` = 'natural' (see
    /// [`Paragraph::writing_direction`]).
    pub direction: Option<crate::WritingDirection>,
}

impl Paragraph {
    /// The paragraph's plain text.
    #[must_use]
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// Appends text, merging with the last run when style and link are the same.
    pub(crate) fn push(&mut self, text: &str, style: CharStyle, link: Option<&str>) {
        match self.runs.last_mut() {
            Some(last) if last.style == style && last.link.as_deref() == link => last.text.push_str(text),
            _ if text.is_empty() => {}
            _ => self.runs.push(Run {
                text: text.to_owned(),
                style,
                link: link.map(str::to_owned),
            }),
        }
    }
}

/// Where text sits vertically in its box.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VerticalAlign {
    /// From the top.
    #[default]
    Top,
    /// Centred (also around a box of height 0).
    Middle,
    /// Ending at the bottom.
    Bottom,
}

/// Text box layout: vertical alignment, shrinking and insets.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TextLayout {
    /// Vertical alignment.
    pub vertical: VerticalAlign,
    /// Text is made smaller until it fits the box.
    pub shrink_to_fit: bool,
    /// Space between box edge and text, in points: left, top, right, bottom.
    pub insets: Option<[f64; 4]>,
    /// Equal columns, when the box has two or more.
    pub columns: Option<crate::Columns>,
}
