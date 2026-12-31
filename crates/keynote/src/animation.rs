//! Slide transitions and object builds (animations), for every generation that stores them
//! (facts: `docs/format/apxl-animation.md`, `docs/format/keynote-iwa.md`; ADR 0025, 0034).

pub use crate::animation_direction::Direction;
pub use crate::animation_effect::Effect;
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
    /// The stored direction code. Keynote 2-5 so far.
    pub direction: Option<i64>,
    /// The direction code decoded for the effect, when its table holds it.
    pub heading: Option<Direction>,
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
    /// The stored direction code.
    pub direction: Option<i64>,
    /// The direction code decoded for the effect, when its table holds it.
    pub heading: Option<Direction>,
    /// Which chunk of its build this entry plays, when the slide lists chunks (one per
    /// paragraph step of a text delivery); `None` plays every step of the build.
    pub chunk: Option<Chunk>,
    /// For an entry playing every step (`chunk` is `None`): the later steps start by
    /// themselves this many seconds after the previous one; `None`: each on a click.
    pub interchunk: Option<f64>,
}

/// The position of a build chunk among the chunks of the same build, in play order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk {
    /// From 0.
    pub index: usize,
    /// How many chunks the build has on the slide.
    pub count: usize,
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
    /// One top-level bullet with its sub-bullets after another.
    ByBulletGroup,
    /// One bullet after another, the newest highlighted and the earlier ones dimmed.
    ByHighlightedBullet,
    /// Another stored value, kept as stored (plays as all at once).
    Other(String),
}

impl Delivery {
    /// From Keynote 6+'s stored name (`All at Once`, ...).
    pub(crate) fn from_name(name: &str) -> Self {
        match name {
            "All at Once" => Self::AllAtOnce,
            "By Paragraph" => Self::ByParagraph,
            "By Bullet" => Self::ByBullet,
            "By Bullet Group" | "By Paragraph Group" => Self::ByBulletGroup,
            "By Highlighted Bullet" | "By Highlighted Paragraph" => Self::ByHighlightedBullet,
            other => Self::Other(other.to_owned()),
        }
    }

    /// From Keynote 2-5's `key:chunking` code (0 all at once, 1 by bullet, 2 by group).
    pub(crate) fn from_chunking(code: &str) -> Self {
        match code {
            "0" => Self::AllAtOnce,
            "1" => Self::ByBullet,
            "2" => Self::ByBulletGroup,
            other => Self::Other(other.to_owned()),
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
        heading: None,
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

/// Numbers each build's chunks: `owners[i]` names the build entry `i` plays (any key).
pub(crate) fn chunk_positions<T: PartialEq>(owners: &[T]) -> Vec<Chunk> {
    owners
        .iter()
        .enumerate()
        .map(|(i, owner)| Chunk {
            index: owners[..i].iter().filter(|o| *o == owner).count(),
            count: owners.iter().filter(|o| *o == owner).count(),
        })
        .collect()
}
