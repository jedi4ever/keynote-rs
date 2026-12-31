//! Stored direction codes of transitions and builds, decoded per effect family (facts:
//! `docs/format/apxl-animation.md`, "Directions"; ADR 0034). Every table is inferred; the
//! format notes say what each rests on.

use crate::animation::Effect;

/// Which way a transition or build moves (for scale effects: how it scales).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Moves from the left edge towards the right ("left to right").
    LeftToRight,
    /// Moves from the right edge towards the left ("right to left").
    RightToLeft,
    /// Moves down ("top to bottom").
    TopToBottom,
    /// Moves up ("bottom to top").
    BottomToTop,
    /// Moves from the top left corner towards the bottom right.
    TopLeftToBottomRight,
    /// Moves from the top right corner towards the bottom left.
    TopRightToBottomLeft,
    /// Moves from the bottom left corner towards the top right.
    BottomLeftToTopRight,
    /// Moves from the bottom right corner towards the top left.
    BottomRightToTopLeft,
    /// The incoming content starts small and grows to its size.
    ScaleUp,
    /// The outgoing content shrinks away.
    ScaleDown,
    /// The outgoing content grows while it fades out.
    ScaleOut,
    /// The incoming content starts larger and shrinks to its size.
    ScaleIn,
}

use Direction::{
    BottomLeftToTopRight, BottomRightToTopLeft, BottomToTop, LeftToRight, RightToLeft, ScaleDown, ScaleIn,
    ScaleOut, ScaleUp, TopLeftToBottomRight, TopRightToBottomLeft, TopToBottom,
};

/// The four sides then the four corners.
const SIDES_THEN_CORNERS: [Direction; 8] = [
    LeftToRight,
    RightToLeft,
    TopToBottom,
    BottomToTop,
    TopLeftToBottomRight,
    TopRightToBottomLeft,
    BottomLeftToTopRight,
    BottomRightToTopLeft,
];

/// `table[code - first]`, when the code lies in the table.
fn from_table(table: &[Direction], first: i64, code: i64) -> Option<Direction> {
    let index = usize::try_from(code.checked_sub(first)?).ok()?;
    table.get(index).copied()
}

impl Direction {
    /// A direction code for its effect family; `None` when the family has no table or the
    /// code is not in it (the viewer then plays the effect as before: from the right).
    /// Transitions and builds share the tables.
    #[must_use]
    pub fn of(effect: Effect, code: i64) -> Option<Self> {
        match effect {
            Effect::Push | Effect::MoveIn | Effect::Reveal => from_table(&SIDES_THEN_CORNERS, 10, code),
            Effect::Cube | Effect::Flip => from_table(&SIDES_THEN_CORNERS[..4], 10, code),
            Effect::Wipe => from_table(&SIDES_THEN_CORNERS[..4], 20, code),
            Effect::Scale => from_table(&[ScaleUp, ScaleDown, ScaleOut, ScaleIn], 30, code),
            _ => None,
        }
    }
}
