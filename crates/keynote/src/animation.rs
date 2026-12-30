//! Slide transitions and object builds (animations), for every generation that stores them
//! (facts: `docs/format/apxl-animation.md`, `docs/format/keynote-iwa.md`; ADR 0025).

use crate::Layer;

/// How a slide hands over to the next one in a show.
#[derive(Debug, Clone, PartialEq)]
pub struct Transition {
    /// The effect name as stored, e.g. `apple:dissolve` or `com.apple.iWork.Keynote.BLTSwap`.
    pub kind: String,
    /// The family of the effect.
    pub effect: Effect,
    /// Seconds the effect runs, when stored.
    pub duration: Option<f64>,
    /// Seconds before an automatic transition starts, when stored.
    pub delay: Option<f64>,
    /// Starts by itself (after `delay`) instead of on a click. Keynote 2-5 so far.
    pub automatic: bool,
    /// The stored direction code (meaning per effect, not decoded). Keynote 2-5 so far.
    pub direction: Option<i64>,
}

/// One build: an object appearing, leaving or moving on the slide.
#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    /// What the build animates: the slide objects one drawable became (a shape with text
    /// is a shape and a text block).
    pub targets: Vec<Layer>,
    /// In, out or action.
    pub kind: BuildKind,
    /// The effect name as stored, e.g. `apple:dissolve`.
    pub effect_name: String,
    /// The family of the effect.
    pub effect: Effect,
    /// How the object's text is delivered.
    pub delivery: Delivery,
    /// Seconds the effect runs, when stored.
    pub duration: Option<f64>,
    /// Seconds after its trigger that the build starts.
    pub delay: f64,
    /// What starts it.
    pub trigger: Trigger,
}

/// Whether a build brings an object in, takes it out or animates it in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildKind {
    /// The object is hidden until the build (Keynote's "Build In").
    In,
    /// The object leaves with the build ("Build Out").
    Out,
    /// The object stays and is animated ("Action").
    Action,
}

/// What starts a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// A click or key press.
    OnClick,
    /// The end of the previous build (or the slide's arrival for the first build).
    AfterPrevious,
    /// The start of the previous build.
    WithPrevious,
}

/// How a text object's paragraphs are built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// The whole object at once.
    AllAtOnce,
    /// One paragraph after another.
    ByParagraph,
    /// One bullet after another.
    ByBullet,
    /// Another stored value, kept as stored.
    Other(String),
}

impl Delivery {
    /// From Keynote 6+'s stored name (`All at Once`, ...).
    pub(crate) fn from_name(name: &str) -> Self {
        match name {
            "All at Once" => Self::AllAtOnce,
            "By Paragraph" => Self::ByParagraph,
            "By Bullet" => Self::ByBullet,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// A small set of effect families the many stored effect names fall into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Shows or hides at once.
    Appear,
    /// Fades (dissolve, fade through colour).
    Dissolve,
    /// Moves in from (or out to) a side.
    MoveIn,
    /// Pushes the previous content away.
    Push,
    /// Uncovers by moving the previous content away.
    Reveal,
    /// Wipes across.
    Wipe,
    /// Grows or shrinks (scale, zoom).
    Scale,
    /// Starts a movie or web video.
    MediaStart,
    /// An action in place (pulse, ...).
    Emphasis,
    /// Any other effect (3D, particles, ...).
    Other,
}

impl Effect {
    /// The family of a stored effect name.
    #[must_use]
    pub fn of(name: &str) -> Self {
        let name = name.to_ascii_lowercase();
        let short = name.rsplit([':', '.']).next().unwrap_or(&name);
        let has = |word: &str| short.contains(word);
        if has("movie-start") || has("video-start") {
            Self::MediaStart
        } else if short.starts_with("action-") {
            Self::Emphasis
        } else if has("appear") {
            Self::Appear
        } else if has("dissolve") || has("fade") {
            Self::Dissolve
        } else if has("movein") || has("move-in") {
            Self::MoveIn
        } else if has("push") {
            Self::Push
        } else if has("reveal") {
            Self::Reveal
        } else if has("wipe") {
            Self::Wipe
        } else if has("scale") || has("zoom") {
            Self::Scale
        } else {
            Self::Other
        }
    }
}

/// A transition from its stored kind; `none` is no transition.
pub(crate) fn transition(kind: &str) -> Option<Transition> {
    (kind != "none" && !kind.is_empty()).then(|| Transition {
        kind: kind.to_owned(),
        effect: Effect::of(kind),
        duration: None,
        delay: None,
        automatic: false,
        direction: None,
    })
}

/// The trigger from an automatic flag and a referent (1 after the previous build, 0 with it).
pub(crate) fn trigger(automatic: bool, after: bool) -> Trigger {
    match (automatic, after) {
        (false, _) => Trigger::OnClick,
        (true, true) => Trigger::AfterPrevious,
        (true, false) => Trigger::WithPrevious,
    }
}
