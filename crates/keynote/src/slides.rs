/// Where a slide is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideRef {
    /// Keynote 6+: the identifier of the `KN.SlideArchive` object (type 5).
    Object(u64),
    /// Keynote 1 to 5: the position of the slide element in the XML slide list.
    XmlElement(usize),
}

/// One slide: where it is stored, its visible text, its speaker notes and its tables.
#[derive(Debug, Clone, PartialEq)]
pub struct Slide {
    /// Where the slide is stored.
    pub reference: SlideRef,
    /// Text of the slide's visible text-bearing objects (placeholders, text boxes, shapes,
    /// bullets), one block per object, in stored order. Tables are not included yet.
    pub text: Vec<TextBlock>,
    /// Paragraphs of the speaker notes.
    pub notes: Vec<String>,
    /// The slide's tables, in stored order.
    pub tables: Vec<crate::Table>,
    /// The slide's pictures and movies, in stored order.
    pub media: Vec<crate::Media>,
    /// Drawn shapes, in drawing order.
    pub shapes: Vec<crate::Shape>,
    /// The slide's background (its own, else its master's), when known.
    pub background: Option<crate::Fill>,
    /// The slide's comments (sticky notes), in stored order.
    pub comments: Vec<crate::Comment>,
    /// Index into [`crate::Presentation::masters`] of the master this slide is based on.
    pub master: Option<usize>,
    /// Skipped in the show (Keynote's "Skip Slide"); still in the file. Keynote 6+ so far.
    pub skipped: bool,
    /// Outline level in the slide navigator: 0 at the top, 1 indented under the slide
    /// before it, and so on (slide groups, ADR 0044).
    pub depth: u32,
    /// Keynote's own small picture of the slide (a package entry), when stored.
    pub thumbnail: Option<String>,
    /// Drawing order of shapes, pictures, text and tables, back to front; empty when not
    /// known (then: shapes, media, text, tables, charts).
    pub order: Vec<Layer>,
    /// The slide's charts, in stored order.
    pub charts: Vec<crate::Chart>,

    /// How the show moves on from this slide to the next, when stored.
    pub transition: Option<crate::Transition>,
    /// The slide's builds (animations of its objects), in play order.
    pub builds: Vec<crate::Build>,
}

/// One object in a slide's drawing order: an index into the slide's list of that kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// `shapes[i]`.
    Shape(usize),
    /// `media[i]`.
    Media(usize),
    /// `text[i]`.
    Text(usize),
    /// `tables[i]`.
    Table(usize),
    /// `charts[i]`.
    Chart(usize),
}

/// A master slide (a layout slides are based on).
#[derive(Debug, Clone, PartialEq)]
pub struct Master {
    /// Where the master is stored (an XML element index counts the masters in order).
    pub reference: SlideRef,
    /// Its name, e.g. `Title & Bullets`.
    pub name: Option<String>,
    /// Text shown on every slide using it (text boxes and shapes; placeholders, which are
    /// only prompts, left out). Keynote 6+ so far.
    pub text: Vec<TextBlock>,
    /// Pictures and movies shown on every slide using it. Keynote 6+ so far.
    pub media: Vec<crate::Media>,
    /// Drawn shapes, in drawing order.
    pub shapes: Vec<crate::Shape>,
    /// Drawing order, as for slides.
    pub order: Vec<Layer>,
}

/// The paragraphs of one text-bearing object. A tab is `\t`, a line break inside a
/// paragraph is U+2028; object anchors (U+FFFC) are removed and empty paragraphs dropped.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextBlock {
    /// Paragraphs in order, as plain text (a paragraph holding only a picture is left out).
    pub paragraphs: Vec<String>,
    /// The same paragraphs with runs and styles (Keynote 6+ so far; one unstyled run per
    /// paragraph elsewhere).
    pub styled: Vec<crate::Paragraph>,
    /// Where the object sits on the slide, when known.
    pub frame: Option<crate::Frame>,
    /// Opacity of the text box from 0.0 to 1.0, when below 1.
    pub opacity: Option<f64>,
    /// How text sits in the box, when stored.
    pub layout: Option<crate::TextLayout>,
    /// Turn of the box in degrees, counter-clockwise, about its centre (0 when upright).
    pub rotation: f64,
    /// The slide's title: the title placeholder (Keynote 4+) or the top level of the
    /// bullet outline (Keynote 1-3). See [`Slide::title`].
    pub title: bool,
}

impl TextBlock {
    /// Splits stored text into paragraphs at `\n` and U+2029.
    pub(crate) fn from_stored_text(text: &str) -> Self {
        Self::from_paragraphs(text.split(['\n', '\u{2029}']).map(str::to_owned))
    }

    /// Cleans paragraphs: drops U+FFFC and paragraphs that are empty or only whitespace.
    pub(crate) fn from_paragraphs(paragraphs: impl IntoIterator<Item = String>) -> Self {
        let unstyled = |text: String| crate::Paragraph {
            runs: vec![crate::Run {
                text,
                style: crate::CharStyle::default(),
                link: None,
                picture: None,
            }],
            ..crate::Paragraph::default()
        };
        Self::from_styled(paragraphs.into_iter().map(unstyled).collect())
    }

    /// From styled paragraphs: object anchors and empty paragraphs are dropped; a paragraph
    /// remembers how many empty ones came right before it.
    pub(crate) fn from_styled(styled: Vec<crate::Paragraph>) -> Self {
        let mut styled = styled;
        for paragraph in &mut styled {
            for run in &mut paragraph.runs {
                run.text.retain(|c| c != '\u{fffc}');
            }
            paragraph
                .runs
                .retain(|r| !r.text.is_empty() || r.picture.is_some());
        }
        let (mut blank, mut fonts) = (0, Vec::new());
        for paragraph in &mut styled {
            let empty = !paragraph.has_content();
            if empty {
                // Its own style: as read, else that of its (blank) text.
                let own = paragraph.blank_styles.pop();
                let own = own.or_else(|| paragraph.runs.first().map(|r| r.style.clone()));
                fonts.push(own.unwrap_or_default());
            } else {
                paragraph.blank_styles = std::mem::take(&mut fonts);
            }
            paragraph.blank_before = if empty { 0 } else { std::mem::take(&mut blank) };
            blank += u32::from(empty);
        }
        styled.retain(crate::Paragraph::has_content);
        let paragraphs = Self::plain(&styled);
        Self {
            paragraphs,
            styled,
            frame: None,
            opacity: None,
            layout: None,
            rotation: 0.0,
            title: false,
        }
    }

    /// Plain text of the paragraphs that hold text (one holding only a picture has none).
    pub(crate) fn plain(styled: &[crate::Paragraph]) -> Vec<String> {
        let text = styled.iter().map(crate::Paragraph::text);
        text.filter(|t| !t.trim().is_empty()).collect()
    }

    /// The block placed at `frame`.
    #[must_use]
    pub(crate) fn at(mut self, frame: Option<crate::Frame>) -> Self {
        self.frame = frame;
        self
    }

    /// Whether the block has no paragraph.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.paragraphs.is_empty() && self.styled.is_empty()
    }
}
