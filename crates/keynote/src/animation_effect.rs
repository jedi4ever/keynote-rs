//! The family of a stored effect name (facts: `docs/format/apxl-animation.md`, "Effects").

/// A small set of effect families the many stored effect names fall into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// Shows or hides at once.
    Appear,
    /// Fades (dissolve, fade through colour).
    Dissolve,
    /// Moves in from (or out to) a side (`apple:slide`, move in).
    MoveIn,
    /// Pushes the previous content away.
    Push,
    /// Uncovers by moving the previous content away.
    Reveal,
    /// Wipes across.
    Wipe,
    /// Opens or closes as a circle.
    Iris,
    /// Grows or shrinks (scale, zoom).
    Scale,
    /// Turns over as the faces of a cube.
    Cube,
    /// Flips over like a sheet (revolve, page flip, mosaic flip).
    Flip,
    /// Spins about its centre while fading (spin, twirl).
    Spin,
    /// Starts a movie or web video.
    MediaStart,
    /// An action in place (pulse, ...).
    Emphasis,
    /// Any other effect (doorway, particles, ...).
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
        } else if has("movein") || has("move-in") || has("move in") || short == "slide" {
            Self::MoveIn
        } else if has("push") {
            Self::Push
        } else if has("reveal") {
            Self::Reveal
        } else if has("iris") {
            Self::Iris
        } else if has("wipe") {
            Self::Wipe
        } else if has("scale") || has("zoom") {
            Self::Scale
        } else if has("cube") {
            Self::Cube
        } else if has("revolve") || has("flip") {
            Self::Flip
        } else if has("spin") || has("twirl") {
            Self::Spin
        } else {
            Self::Other
        }
    }
}
