use crate::{Master, Size, Slide};

/// What a generation reader returns.
#[derive(Default)]
pub(crate) struct DeckParts {
    pub slides: Vec<Slide>,
    pub masters: Vec<Master>,
    pub slide_size: Option<Size>,
}
