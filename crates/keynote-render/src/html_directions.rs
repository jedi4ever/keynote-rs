//! Decoded directions on the page: the viewer's codes in `data-anim` and words for the
//! info pane (ADR 0034).

use keynote::Direction;

/// The viewer's code of a direction: the side or corner it moves from and to, or how it
/// scales.
pub(crate) fn direction_code(direction: Direction) -> &'static str {
    match direction {
        Direction::LeftToRight => "lr",
        Direction::RightToLeft => "rl",
        Direction::TopToBottom => "tb",
        Direction::BottomToTop => "bt",
        Direction::TopLeftToBottomRight => "tlbr",
        Direction::TopRightToBottomLeft => "trbl",
        Direction::BottomLeftToTopRight => "bltr",
        Direction::BottomRightToTopLeft => "brtl",
        Direction::ScaleUp => "up",
        Direction::ScaleDown => "down",
        Direction::ScaleOut => "out",
        Direction::ScaleIn => "in",
    }
}

/// A direction in words.
pub(crate) fn direction_label(direction: Direction) -> &'static str {
    match direction {
        Direction::LeftToRight => "left to right",
        Direction::RightToLeft => "right to left",
        Direction::TopToBottom => "top to bottom",
        Direction::BottomToTop => "bottom to top",
        Direction::TopLeftToBottomRight => "top left to bottom right",
        Direction::TopRightToBottomLeft => "top right to bottom left",
        Direction::BottomLeftToTopRight => "bottom left to top right",
        Direction::BottomRightToTopLeft => "bottom right to top left",
        Direction::ScaleUp => "scale up",
        Direction::ScaleDown => "scale down",
        Direction::ScaleOut => "scale out",
        Direction::ScaleIn => "scale in",
    }
}
